# Synthetic broker protocol v1

broker::Broker in iv-security owns up to eight internal sessions. Route by the controller endpoint ID, never by the message. An invalid frame closes only that endpoint. IDs advance monotonically within this broker, including after close. No pipe, listener, kernel handle, shared memory, filesystem or subprocess is exposed. One trusted controller owns one mutable session, an immutable policy and a fresh nonzero session/generation pair. Provide a fresh generation for each controller incarnation. The implementation cannot enforce global uniqueness across separate controllers.

Offset | Size in bytes | Field
---|---|---
0 | 2 | ASCII IV
2 | 1 | version 1
3 | 1 | 1 reserve, 2 cancel
4 | 8 | session
12 | 8 | generation
20 | 8 | sequence
28 | 8 | resource
36 | 8 | ticket

All five integers are nonzero little-endian u64. Exactly 44 bytes. Reject other lengths before field decoding. No variable body. [Reserve fixture](crates/iv-security/tests/fixtures/reserve.hex) encodes session 1, generation 2, sequence 1, resource 5 and ticket 1. Hex is test storage only.

1. Require an open session and valid frame. Check identity and exact next sequence, starting at one. Reject any sequence without a representable successor. Check the controller's explicit Ipc permission for this resource on both operations.
2. Reserve requires ticket equal to sequence and fewer than 32 pending entries. Record ticket → resource in the session map. A reservation is an in-memory marker only.
3. Cancel removes one existing ticket after verifying its resource in this session. A second cancellation is stale. No ticket reuse because sequences never repeat.
4. Return a typed event on success and advance sequence once. On any failure clear the entire map and close irreversibly. Explicit close has the same cleanup. No retries on the same connection.

Length, Header, Opcode, Zero, Session, Sequence, Denied, Stale, Quota and Closed distinguish rejection causes. Numeric IDs are correlation fields, never bearer credentials. A future adapter must bind an authenticated private endpoint to its own session before accepting bytes, reject unsolicited handles, cap buffering and total sessions, rate-limit work, enforce deadlines and terminate the owning job on violation. No cross-process identity or denial-of-service protection is proven here.
