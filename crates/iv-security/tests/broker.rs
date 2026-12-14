use iv_security::broker::{Error, Event, Session, FRAME};
use iv_security::policy::{Capability::Ipc, Policy};

fn session() -> Session {
    let policy = Policy::new(&[(Ipc, 5), (Ipc, 6)]).unwrap();
    Session::new(1u64.try_into().unwrap(), 2u64.try_into().unwrap(), policy)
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
        assert_eq!(session().receive(&msg[..n]), Err(Error::Length));
    }
    assert_eq!(session().receive(&[0; FRAME + 1]), Err(Error::Length));
    for offset in [0, 1, 2, 3, 4, 12, 20, 28, 36] {
        let mut bad = msg.clone();
        bad[offset] = 0;
        let mut s = session();
        assert!(s.receive(&bad).is_err());
        assert_eq!(s.receive(&msg), Err(Error::Closed));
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
        assert_eq!(session().receive(&frame(1, fields)), Err(error));
    }
}

#[test]
fn replay_discards_all_pending_work() {
    let mut s = session();
    let msg = frame(1, [1, 2, 1, 5, 1]);
    assert_eq!(s.receive(&msg), Ok(Event::Reserved(1)));
    assert_eq!(s.receive(&msg), Err(Error::Sequence));
    assert_eq!(s.pending(), 0);
    assert_eq!(s.receive(&msg), Err(Error::Closed));
}

#[test]
fn cancel_is_bound_to_object_session_and_live_ticket() {
    for fields in [[1, 2, 2, 6, 1], [1, 2, 2, 5, 9], [9, 2, 2, 5, 1]] {
        let mut s = session();
        s.receive(&frame(1, [1, 2, 1, 5, 1])).unwrap();
        assert!(s.receive(&frame(2, fields)).is_err());
        assert_eq!(s.pending(), 0);
    }
    let mut s = session();
    s.receive(&frame(1, [1, 2, 1, 5, 1])).unwrap();
    assert_eq!(
        s.receive(&frame(2, [1, 2, 2, 5, 1])),
        Ok(Event::Cancelled(1))
    );
    assert_eq!(s.pending(), 0);
    assert_eq!(s.receive(&frame(2, [1, 2, 3, 5, 1])), Err(Error::Stale));
}

#[test]
fn quota_is_per_session_and_close_is_terminal() {
    let mut s = session();
    for seq in 1..=32 {
        s.receive(&frame(1, [1, 2, seq, 5, seq])).unwrap();
    }
    assert_eq!(s.pending(), 32);
    assert_eq!(s.receive(&frame(1, [1, 2, 33, 5, 33])), Err(Error::Quota));
    assert_eq!(s.pending(), 0);
    let mut fresh = session();
    fresh.close();
    assert_eq!(
        fresh.receive(&frame(1, [1, 2, 1, 5, 1])),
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
    assert_eq!(session().receive(&bytes), Ok(Event::Reserved(1)));
}
