use iv_security::broker::{Broker, Error, Event, FRAME};
use iv_security::policy::{Capability::Ipc, Policy};

use std::num::NonZeroU64;

const FIRST: NonZeroU64 = NonZeroU64::MIN;

fn session() -> Broker {
    let policy = Policy::new(&[(Ipc, 5), (Ipc, 6)]).unwrap();
    let mut broker = Broker::new(2u64.try_into().unwrap());
    assert_eq!(broker.open(policy), Ok(FIRST));
    broker
}

fn frame(op: u8, fields: [u64; 5]) -> Vec<u8> {
    let mut v = vec![b'I', b'V', 1, op];
    for n in fields {
        v.extend(n.to_le_bytes());
    }
    v
}

#[test]
fn lengths_and_headers_fail_closed() {
    let msg = frame(1, [1, 2, 1, 5, 1]);
    for n in 0..FRAME {
        assert_eq!(session().receive(FIRST, &msg[..n]), Err(Error::Length));
    }
    assert_eq!(
        session().receive(FIRST, &[0; FRAME + 1]),
        Err(Error::Length)
    );
    for offset in [0, 1, 2, 3, 4, 12, 20, 28, 36] {
        let mut bad = msg.clone();
        bad[offset] = 0;
        let mut s = session();
        assert!(s.receive(FIRST, &bad).is_err());
        assert_eq!(s.receive(FIRST, &msg), Err(Error::Closed));
    }
}

#[test]
fn session_generation_sequence_and_policy() {
    for (fields, error) in [
        ([9, 2, 1, 5, 1], Error::Session),
        ([1, 9, 1, 5, 1], Error::Session),
        ([1, 2, 2, 5, 2], Error::Sequence),
        ([1, 2, 1, 7, 1], Error::Denied),
        ([1, 2, 1, 5, 8], Error::Stale),
    ] {
        assert_eq!(session().receive(FIRST, &frame(1, fields)), Err(error));
    }
}

#[test]
fn replay_discards_all_pending_work() {
    let mut s = session();
    let msg = frame(1, [1, 2, 1, 5, 1]);
    assert_eq!(s.receive(FIRST, &msg), Ok(Event::Reserved(1)));
    assert_eq!(s.receive(FIRST, &msg), Err(Error::Sequence));
    assert_eq!(s.pending(FIRST), 0);
    assert_eq!(s.receive(FIRST, &msg), Err(Error::Closed));
}

#[test]
fn cancel_is_bound_to_object_session_and_live_ticket() {
    for fields in [[1, 2, 2, 6, 1], [1, 2, 2, 5, 9], [9, 2, 2, 5, 1]] {
        let mut s = session();
        s.receive(FIRST, &frame(1, [1, 2, 1, 5, 1])).unwrap();
        assert!(s.receive(FIRST, &frame(2, fields)).is_err());
        assert_eq!(s.pending(FIRST), 0);
    }
    let mut s = session();
    s.receive(FIRST, &frame(1, [1, 2, 1, 5, 1])).unwrap();
    assert_eq!(
        s.receive(FIRST, &frame(2, [1, 2, 2, 5, 1])),
        Ok(Event::Cancelled(1))
    );
    assert_eq!(s.pending(FIRST), 0);
    assert_eq!(
        s.receive(FIRST, &frame(2, [1, 2, 3, 5, 1])),
        Err(Error::Stale)
    );
}

#[test]
fn quota_is_per_session_and_close_is_terminal() {
    let mut s = session();
    for seq in 1..=32 {
        s.receive(FIRST, &frame(1, [1, 2, seq, 5, seq])).unwrap();
    }
    assert_eq!(s.pending(FIRST), 32);
    assert_eq!(
        s.receive(FIRST, &frame(1, [1, 2, 33, 5, 33])),
        Err(Error::Quota)
    );
    assert_eq!(s.pending(FIRST), 0);
    let mut fresh = session();
    fresh.close(FIRST);
    assert_eq!(
        fresh.receive(FIRST, &frame(1, [1, 2, 1, 5, 1])),
        Err(Error::Closed)
    );
}

#[test]
fn wire_fixture_matches_independent_encoding() {
    let encoded = include_str!("fixtures/reserve.hex").trim_end();
    let bytes: Vec<u8> = (0..encoded.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&encoded[i..i + 2], 16).unwrap())
        .collect();
    assert_eq!(frame(1, [1, 2, 1, 5, 1]), bytes);
    assert_eq!(session().receive(FIRST, &bytes), Ok(Event::Reserved(1)));
}

#[test]
fn transport_binding_prevents_routing_by_claimed_id() {
    let mut broker = session();
    let other = broker.open(Policy::new(&[(Ipc, 5)]).unwrap()).unwrap();
    let msg = frame(1, [1, 2, 1, 5, 1]);
    assert_eq!(broker.receive(other, &msg), Err(Error::Session));
    assert_eq!(broker.receive(FIRST, &msg), Ok(Event::Reserved(1)));
    assert_eq!(broker.receive(other, &msg), Err(Error::Closed));
    assert_eq!(broker.pending(FIRST), 1);
}

#[test]
fn controller_limits_sessions_and_does_not_recycle_closed_ids() {
    let mut broker = session();
    for _ in 1..8 {
        broker.open(Policy::default()).unwrap();
    }
    assert_eq!(broker.open(Policy::default()), Err(Error::Quota));
    broker.close(FIRST);
    let next = broker.open(Policy::new(&[(Ipc, 5)]).unwrap()).unwrap();
    assert_eq!(next.get(), 9);
    assert_eq!(
        broker.receive(next, &frame(1, [1, 2, 1, 5, 1])),
        Err(Error::Session)
    );
}

#[test]
fn every_single_bit_change_to_a_reservation_fails_closed() {
    let initial = frame(1, [1, 2, 1, 5, 1]);
    for bit in 0..FRAME * 8 {
        let mut bad = initial.clone();
        bad[bit / 8] ^= 1 << (bit % 8);
        let mut broker = session();
        assert!(broker.receive(FIRST, &bad).is_err(), "bit {bit}");
        assert_eq!(broker.receive(FIRST, &initial), Err(Error::Closed));
    }
}
