//! Static inventory comparison. Never resolve a host path or bind an address.
use crate::{Image, Symbol, Target};
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    TooLarge,
    NotLibrary,
    MissingIdentity,
    DuplicateModule,
    DuplicateSymbol,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Finding {
    MissingModule,
    MissingSymbol,
    /// The referenced symbol is present. ABI compatibility remains unproven.
    Present,
    /// No secondary module search is performed.
    Forwarded,
}

#[derive(Default)]
struct Library<'a> {
    names: BTreeMap<&'a str, Finding>,
    ordinals: BTreeMap<u32, Finding>,
}

/// Return one finding per direct import, preserving order. The closed input
/// set is authoritative for this experiment. No ambient host libraries.
pub fn compare(consumer: &Image, providers: &[&Image]) -> Result<Vec<Finding>, Error> {
    if providers.len() > 64 || consumer.imports.len() > 4096 {
        return Err(Error::TooLarge);
    }
    let mut modules = BTreeMap::new();
    let mut symbols = 0;
    for provider in providers {
        if !provider.is_dll {
            return Err(Error::NotLibrary);
        }
        let id = provider.module.as_deref().ok_or(Error::MissingIdentity)?;
        if id.len() > 255 {
            return Err(Error::TooLarge);
        }
        if provider.exports.len() > 16384 - symbols {
            return Err(Error::TooLarge);
        }
        symbols += provider.exports.len();
        let mut library = Library::default();
        for entry in &provider.exports {
            let status = match entry.target {
                Target::Address(_) => Finding::Present,
                Target::Forwarder(_) => Finding::Forwarded,
            };
            if library.ordinals.insert(entry.ordinal, status).is_some() {
                return Err(Error::DuplicateSymbol);
            }
            if let Some(name) = entry.name.as_deref() {
                if name.len() > 255 {
                    return Err(Error::TooLarge);
                }
                if library.names.insert(name, status).is_some() {
                    return Err(Error::DuplicateSymbol);
                }
            }
        }
        if modules.insert(id.to_ascii_lowercase(), library).is_some() {
            return Err(Error::DuplicateModule);
        }
    }
    let mut results = Vec::with_capacity(consumer.imports.len());
    for import in &consumer.imports {
        if import.library.len() > 255 {
            return Err(Error::TooLarge);
        }
        let Some(lib) = modules.get(&import.library.to_ascii_lowercase()) else {
            results.push(Finding::MissingModule);
            continue;
        };
        let found = match &import.symbol {
            Symbol::Name { name, .. } => lib.names.get(name.as_str()),
            Symbol::Ordinal(index) => lib.ordinals.get(&u32::from(*index)),
        };
        results.push(found.copied().unwrap_or(Finding::MissingSymbol));
    }
    Ok(results)
}
