//! One in-memory session per private endpoint. No transport or host operations.
use crate::policy::{check, Capability, Policy, Request};
use std::collections::BTreeMap;
use std::num::NonZeroU64;

const MAX_PENDING: usize = 32;
pub const FRAME: usize = 44;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Closed,
    Length,
    Header,
    Opcode,
    Zero,
    Session,
    Sequence,
    Stale,
    Denied,
    Quota,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Reserved(u64),
    Cancelled(u64),
}

#[derive(Debug)]
enum Action {
    Reserve,
    Cancel,
}

struct Message {
    action: Action,
    session: u64,
    generation: u64,
    sequence: u64,
    resource: NonZeroU64,
    ticket: u64,
}

fn decode(frame: &[u8]) -> Result<Message, Error> {
    let frame: &[u8; FRAME] = frame.try_into().map_err(|_| Error::Length)?;
    if frame[..3] != *b"IV\x01" {
        return Err(Error::Header);
    }
    let action = match frame[3] {
        1 => Action::Reserve,
        2 => Action::Cancel,
        _ => return Err(Error::Opcode),
    };
    let (words, []) = frame[4..].as_chunks::<8>() else {
        return Err(Error::Length);
    };
    let words: &[[u8; 8]; 5] = words.try_into().map_err(|_| Error::Length)?;
    let fields = words.map(u64::from_le_bytes);
    if fields.contains(&0) {
        return Err(Error::Zero);
    }
    let [session, generation, sequence, resource, ticket] = fields;
    Ok(Message {
        action,
        session,
        generation,
        sequence,
        resource: NonZeroU64::new(resource).ok_or(Error::Zero)?,
        ticket,
    })
}

pub struct Session {
    id: NonZeroU64,
    generation: NonZeroU64,
    policy: Policy,
    next: Option<u64>,
    pending: BTreeMap<u64, NonZeroU64>,
}

impl Session {
    /// Controller supplies a fresh session identity and an immutable local policy.
    pub fn new(id: NonZeroU64, generation: NonZeroU64, policy: Policy) -> Self {
        Self {
            id,
            generation,
            policy,
            next: Some(1),
            pending: BTreeMap::new(),
        }
    }

    pub fn close(&mut self) {
        self.next = None;
        self.pending.clear();
    }

    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    /// Any protocol violation invalidates the entire session, including all tickets.
    pub fn receive(&mut self, frame: &[u8]) -> Result<Event, Error> {
        let next = self.next.ok_or(Error::Closed)?;
        let result = decode(frame).and_then(|msg| self.apply(msg, next));
        if result.is_err() {
            self.close();
        }
        result
    }

    fn apply(&mut self, msg: Message, next: u64) -> Result<Event, Error> {
        if msg.session != self.id.get() || msg.generation != self.generation.get() {
            return Err(Error::Session);
        }
        if msg.sequence != next {
            return Err(Error::Sequence);
        }
        let following = next.checked_add(1).ok_or(Error::Sequence)?;
        check(
            Some(&self.policy),
            Request::Scoped(Capability::Ipc, msg.resource),
        )
        .map_err(|_| Error::Denied)?;
        let event = match msg.action {
            Action::Reserve => {
                if msg.ticket != next {
                    return Err(Error::Stale);
                }
                if self.pending.len() >= MAX_PENDING {
                    return Err(Error::Quota);
                }
                self.pending.insert(msg.ticket, msg.resource);
                Event::Reserved(msg.ticket)
            }
            Action::Cancel => {
                if self.pending.get(&msg.ticket) != Some(&msg.resource) {
                    return Err(Error::Stale);
                }
                self.pending.remove(&msg.ticket);
                Event::Cancelled(msg.ticket)
            }
        };
        self.next = Some(following);
        Ok(event)
    }
}
