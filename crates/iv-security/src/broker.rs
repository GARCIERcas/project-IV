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

/// One controller per fresh transport generation. IDs are never recycled within it.
pub struct Broker {
    generation: NonZeroU64,
    next_id: Option<NonZeroU64>,
    sessions: BTreeMap<NonZeroU64, Session>,
}

impl Broker {
    pub fn new(generation: NonZeroU64) -> Self {
        Self {
            generation,
            next_id: Some(NonZeroU64::MIN),
            sessions: BTreeMap::new(),
        }
    }

    pub fn open(&mut self, policy: Policy) -> Result<NonZeroU64, Error> {
        if self.sessions.len() >= 8 {
            return Err(Error::Quota);
        }
        let id = self.next_id.ok_or(Error::Sequence)?;
        self.next_id = id.get().checked_add(1).and_then(NonZeroU64::new);
        self.sessions
            .insert(id, Session::new(id, self.generation, policy));
        Ok(id)
    }

    /// The transport supplies the endpoint ID. Never route by the frame's claimed ID.
    pub fn receive(&mut self, endpoint: NonZeroU64, frame: &[u8]) -> Result<Event, Error> {
        let session = self.sessions.get_mut(&endpoint).ok_or(Error::Closed)?;
        let result = session.receive(frame);
        if result.is_err() {
            self.close(endpoint);
        }
        result
    }

    pub fn close(&mut self, endpoint: NonZeroU64) {
        self.sessions.remove(&endpoint);
    }

    pub fn pending(&self, endpoint: NonZeroU64) -> usize {
        self.sessions.get(&endpoint).map_or(0, |s| s.pending.len())
    }
}

struct Session {
    id: NonZeroU64,
    generation: NonZeroU64,
    policy: Policy,
    next: u64,
    pending: BTreeMap<u64, NonZeroU64>,
}

impl Session {
    /// Controller supplies a fresh session identity and an immutable local policy.
    fn new(id: NonZeroU64, generation: NonZeroU64, policy: Policy) -> Self {
        Self {
            id,
            generation,
            policy,
            next: 1,
            pending: BTreeMap::new(),
        }
    }

    fn receive(&mut self, frame: &[u8]) -> Result<Event, Error> {
        let next = self.next;
        let msg = decode(frame)?;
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
        self.next = following;
        Ok(event)
    }
}
