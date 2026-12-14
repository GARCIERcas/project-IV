//! Unprivileged validation and synthetic protocol state. No OS authority.
#![forbid(unsafe_code)]

pub mod broker;
pub mod checkpoint;
pub mod inventory;
pub mod manifest;
pub mod path;
pub mod policy;
#[cfg(windows)]
pub mod windows;
