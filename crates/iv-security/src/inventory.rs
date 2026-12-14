//! Compare measurements from an external verifier. This does not authenticate
//! the verifier, open a path, load an image or issue an execution permit.
use crate::checkpoint::{compare, Mismatch, Snapshot};
use crate::manifest::Reviewed;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy)]
pub struct Measurement<'a> {
    pub location: &'a str,
    pub publisher_id: &'a str,
    pub sha256: [u8; 32],
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Snapshot(Mismatch),
    Count,
    Duplicate,
    Location,
    Publisher,
    Digest,
}

pub fn reconcile(
    reviewed: &Reviewed<'_>,
    snapshot: Option<&Snapshot<'_>>,
    now: u64,
    measurements: &[Measurement<'_>],
) -> Result<(), Error> {
    compare(reviewed, snapshot, now).map_err(Error::Snapshot)?;
    if measurements.len() != reviewed.components().len() {
        return Err(Error::Count);
    }
    let mut by_path = BTreeMap::new();
    for measured in measurements {
        crate::path::relative(measured.location).map_err(|_| Error::Location)?;
        if by_path.insert(measured.location, measured).is_some() {
            return Err(Error::Duplicate);
        }
    }
    for component in reviewed.components() {
        let measured = by_path.get(component.location).ok_or(Error::Location)?;
        if measured.publisher_id != component.publisher {
            return Err(Error::Publisher);
        }
        // Reviewed guarantees exactly 64 lowercase ASCII hexadecimal digits.
        for (pair, byte) in component
            .digest
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .zip(measured.sha256)
        {
            let hex = b"0123456789abcdef";
            if *pair != [hex[usize::from(byte >> 4)], hex[usize::from(byte & 15)]] {
                return Err(Error::Digest);
            }
        }
    }
    Ok(())
}
