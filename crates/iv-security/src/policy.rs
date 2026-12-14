//! Caller-supplied local ceilings cannot turn an inventory into a grant.
use std::collections::BTreeSet;
use std::num::NonZeroU64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Capability {
    ReadContent,
    ReadRuntime,
    WriteConfig,
    WriteSave,
    WriteCache,
    SessionTemp,
    Device,
    Ipc,
}

impl Capability {
    pub(crate) fn decode(name: &str) -> Option<Self> {
        Some(match name {
            "read-content" => Self::ReadContent,
            "read-runtime" => Self::ReadRuntime,
            "write-config" => Self::WriteConfig,
            "write-save" => Self::WriteSave,
            "write-cache" => Self::WriteCache,
            "session-temp" => Self::SessionTemp,
            "device" => Self::Device,
            "ipc" => Self::Ipc,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Scoped(Capability, NonZeroU64),
    Network,
    Execute,
    Elevate,
    OtherProcess,
    ArbitraryFile,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Denial {
    Missing,
    Invalid,
    OutsideScope,
    Disabled,
}

#[derive(Debug, Default)]
pub struct Policy(BTreeSet<(Capability, NonZeroU64)>);

impl Policy {
    /// Local configuration only. A malformed entry invalidates the entire set.
    pub fn new(entries: &[(Capability, u64)]) -> Result<Self, Denial> {
        if entries.len() > 64 {
            return Err(Denial::Invalid);
        }
        let mut policy = Self::default();
        for &(cap, id) in entries {
            if !policy
                .0
                .insert((cap, NonZeroU64::new(id).ok_or(Denial::Invalid)?))
            {
                return Err(Denial::Invalid);
            }
        }
        Ok(policy)
    }
}

/// Only synthetic in-memory ticket IPC can pass. No privileged action is performed.
pub fn check(policy: Option<&Policy>, request: Request) -> Result<(), Denial> {
    let policy = policy.ok_or(Denial::Missing)?;
    match request {
        Request::Scoped(Capability::Ipc, id) => {
            if policy.0.contains(&(Capability::Ipc, id)) {
                Ok(())
            } else {
                Err(Denial::OutsideScope)
            }
        }
        _ => Err(Denial::Disabled),
    }
}
