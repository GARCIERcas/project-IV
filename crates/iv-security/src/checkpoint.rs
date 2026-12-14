//! Consistency against a separately supplied offline snapshot.
//! Snapshot authenticity, trusted time and persistence are external prerequisites.
use crate::manifest::{Reviewed, MAX_BYTES};

#[derive(Debug, PartialEq, Eq)]
pub enum Mismatch {
    Missing,
    InvalidRevocations,
    Stale,
    Key,
    Revoked,
    Release,
    Generation,
    Payload,
}

/// This type is plain data, never a proof of signature or authorization.
pub struct Snapshot<'a> {
    pub from: u64,
    pub until: u64,
    pub active_key: &'a str,
    pub revoked_keys: &'a [&'a str],
    pub release: &'a str,
    pub generation: u64,
    pub payload: &'a [u8],
}

/// Exact approved-generation comparison. Refuse even a newer release until
/// a separately reviewed snapshot has been provisioned for it.
pub fn compare(
    review: &Reviewed<'_>,
    snapshot: Option<&Snapshot<'_>>,
    now: u64,
) -> Result<(), Mismatch> {
    let pin = snapshot.ok_or(Mismatch::Missing)?;
    if pin.from == 0 || now < pin.from || now >= pin.until || !review.current_at(now) {
        return Err(Mismatch::Stale);
    }
    let (release, generation, key) = review.identity();
    if pin.revoked_keys.len() > 256 {
        return Err(Mismatch::InvalidRevocations);
    }
    let mut revoked = std::collections::BTreeSet::new();
    for &entry in pin.revoked_keys {
        if crate::path::identifier(entry).is_err() || !revoked.insert(entry) {
            return Err(Mismatch::InvalidRevocations);
        }
    }
    if revoked.contains(key) {
        return Err(Mismatch::Revoked);
    }
    if pin.active_key != key {
        return Err(Mismatch::Key);
    }
    if pin.release != release {
        return Err(Mismatch::Release);
    }
    if pin.generation != generation {
        return Err(Mismatch::Generation);
    }
    if pin.payload.len() > MAX_BYTES || review.payload() != pin.payload {
        return Err(Mismatch::Payload);
    }
    Ok(())
}
