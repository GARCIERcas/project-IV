//! A deliberately narrow ASCII subset. No filesystem resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathError {
    Length,
    Character,
    Reserved,
}

/// Canonical identifiers are single lowercase slugs, never paths.
pub fn identifier(value: &str) -> Result<(), PathError> {
    if !(1..=64).contains(&value.len()) {
        return Err(PathError::Length);
    }
    if !value.as_bytes()[0].is_ascii_lowercase()
        || value.ends_with('-')
        || !value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(PathError::Character);
    }
    reserved(value)
}

fn reserved(stem: &str) -> Result<(), PathError> {
    if matches!(stem, "con" | "aux" | "prn" | "nul")
        || (stem.len() == 4
            && (stem.starts_with("com") || stem.starts_with("lpt"))
            && stem.as_bytes()[3].is_ascii_digit())
    {
        return Err(PathError::Reserved);
    }
    Ok(())
}

pub fn relative(value: &str) -> Result<(), PathError> {
    if !(1..=240).contains(&value.len()) {
        return Err(PathError::Length);
    }
    for part in value.split('/') {
        if !(1..=64).contains(&part.len()) {
            return Err(PathError::Length);
        }
        if part.starts_with('.')
            || part.ends_with('.')
            || part.contains("..")
            || !part.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_' | b'.')
            })
        {
            return Err(PathError::Character);
        }
        reserved(part.split_once('.').map_or(part, |(stem, _)| stem))?;
    }
    Ok(())
}
