//! Borrow the original canonical payload. No signature, authority or IO.
use crate::{path, policy::Capability};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_BYTES: usize = 65_536;
const MAX_COMPONENTS: usize = 64;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Size,
    Encoding,
    Field(&'static str),
    Schema,
    Number,
    Time,
    Rollback,
    Identity,
    Architecture,
    Version,
    Path,
    Digest,
    Order,
    Duplicate,
    Capability,
    MissingDependency,
    Cycle,
    Relationship,
}

#[derive(Debug)]
pub struct Component<'a> {
    pub id: &'a str,
    pub version: &'a str,
    pub architecture: &'a str,
    pub location: &'a str,
    pub digest: &'a str,
    pub publisher: &'a str,
    pub provenance: &'a str,
    pub license: &'a str,
    pub dependencies: Vec<&'a str>,
    pub capabilities: Vec<Capability>,
}

#[derive(Debug)]
pub struct Parsed<'a> {
    bytes: &'a [u8],
    release: &'a str,
    generation: u64,
    start: u64,
    end: u64,
    key: &'a str,
    components: Vec<Component<'a>>,
}

/// Structural evidence only. No constructor for a trusted or executable result.
#[derive(Debug)]
pub struct Reviewed<'a>(Parsed<'a>);

impl<'a> Reviewed<'a> {
    pub(crate) fn current_at(&self, time: u64) -> bool {
        self.0.start <= time && time < self.0.end
    }

    pub fn payload(&self) -> &'a [u8] {
        self.0.bytes
    }

    pub fn components(&self) -> &[Component<'a>] {
        &self.0.components
    }

    pub fn identity(&self) -> (&'a str, u64, &'a str) {
        (self.0.release, self.0.generation, self.0.key)
    }
}

fn number(text: &str) -> Result<u64, Error> {
    if text.starts_with('0') || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::Number);
    }
    text.parse().map_err(|_| Error::Number)
}

fn list(text: &str) -> Result<Vec<&str>, Error> {
    if text == "-" {
        return Ok(Vec::new());
    }
    let mut items: Vec<&str> = Vec::new();
    for item in text.split(',') {
        if items.len() >= MAX_COMPONENTS {
            return Err(Error::Size);
        }
        path::identifier(item).map_err(|_| Error::Identity)?;
        if items.last().is_some_and(|&prev| prev >= item) {
            return Err(Error::Order);
        }
        items.push(item);
    }
    Ok(items)
}

fn field<'a>(
    lines: &mut impl Iterator<Item = &'a str>,
    key: &'static str,
) -> Result<&'a str, Error> {
    let (name, value) = lines
        .next()
        .and_then(|s| s.split_once('='))
        .ok_or(Error::Field(key))?;
    if name != key || value.is_empty() || value.contains('=') {
        return Err(Error::Field(key));
    }
    Ok(value)
}

pub fn parse(bytes: &[u8]) -> Result<Parsed<'_>, Error> {
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return Err(Error::Size);
    }
    if !bytes.ends_with(b"\n") || !bytes.iter().all(|b| b.is_ascii_graphic() || *b == b'\n') {
        return Err(Error::Encoding);
    }
    let mut lines = std::str::from_utf8(bytes)
        .map_err(|_| Error::Encoding)?
        .split_terminator('\n')
        .peekable();
    if field(&mut lines, "schema")? != "1" {
        return Err(Error::Schema);
    }
    let release = field(&mut lines, "release")?;
    let generation = number(field(&mut lines, "generation")?)?;
    let start = number(field(&mut lines, "from")?)?;
    let end = number(field(&mut lines, "until")?)?;
    let key = field(&mut lines, "key")?;
    let mut components = Vec::new();
    while lines.peek().is_some() {
        if components.len() == MAX_COMPONENTS {
            return Err(Error::Size);
        }
        components.push(Component {
            id: field(&mut lines, "id")?,
            version: field(&mut lines, "version")?,
            architecture: field(&mut lines, "arch")?,
            location: field(&mut lines, "path")?,
            digest: field(&mut lines, "sha256")?,
            publisher: field(&mut lines, "publisher")?,
            provenance: field(&mut lines, "source")?,
            license: field(&mut lines, "license")?,
            dependencies: list(field(&mut lines, "requires")?)?,
            capabilities: list(field(&mut lines, "caps")?)?
                .into_iter()
                .map(|name| Capability::decode(name).ok_or(Error::Capability))
                .collect::<Result<_, _>>()?,
        });
    }
    if components.is_empty() {
        return Err(Error::Field("id"));
    }
    Ok(Parsed {
        bytes,
        release,
        generation,
        start,
        end,
        key,
        components,
    })
}

fn check_component(c: &Component<'_>) -> Result<(), Error> {
    for name in [c.id, c.publisher, c.provenance, c.license] {
        path::identifier(name).map_err(|_| Error::Identity)?;
    }
    if c.architecture != "x86_64-pc-windows-msvc" {
        return Err(Error::Architecture);
    }
    if c.version.split('.').count() != 3
        || !c.version.split('.').all(|s| s == "0" || number(s).is_ok())
    {
        return Err(Error::Version);
    }
    path::relative(c.location).map_err(|_| Error::Path)?;
    let ext = if c.id == "probe" { "exe" } else { "dll" };
    if c.location != format!("bin/{}.{ext}", c.id) {
        return Err(Error::Path);
    }
    if c.digest.len() != 64
        || !c
            .digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(Error::Digest);
    }
    Ok(())
}

/// Trusted caller supplies review time, generation floor and permitted directed edges.
/// These are inputs to a consistency check, never derived from manifest claims.
pub fn validate<'a>(
    parsed: Parsed<'a>,
    now: u64,
    floor: u64,
    edges: &[(&str, &str)],
) -> Result<Reviewed<'a>, Error> {
    for name in [parsed.release, parsed.key] {
        path::identifier(name).map_err(|_| Error::Identity)?;
    }
    if now < parsed.start || now >= parsed.end {
        return Err(Error::Time);
    }
    if floor == 0 || parsed.generation < floor {
        return Err(Error::Rollback);
    }
    if edges.len() > MAX_COMPONENTS * MAX_COMPONENTS {
        return Err(Error::Size);
    }
    for &(from, to) in edges {
        if path::identifier(from).is_err() || path::identifier(to).is_err() || from == to {
            return Err(Error::Relationship);
        }
    }
    let allowed: BTreeSet<_> = edges.iter().copied().collect();
    if allowed.len() != edges.len() {
        return Err(Error::Relationship);
    }
    let mut graph = BTreeMap::new();
    let mut previous: Option<&str> = None;
    for c in &parsed.components {
        check_component(c)?;
        if graph.insert(c.id, &c.dependencies).is_some() {
            return Err(Error::Duplicate);
        }
        if previous.is_some_and(|prev| prev > c.id) {
            return Err(Error::Order);
        }
        previous = Some(c.id);
    }

    // Only the synthetic probe may be a root. Each pass removes ready nodes.
    let mut incoming = BTreeSet::new();
    for (&id, deps) in &graph {
        for &dep in deps.iter() {
            if !graph.contains_key(dep) {
                return Err(Error::MissingDependency);
            }
            if !allowed.contains(&(id, dep)) {
                return Err(Error::Relationship);
            }
            incoming.insert(dep);
        }
    }
    let mut done: BTreeSet<&str> = BTreeSet::new();
    while done.len() != graph.len() {
        let before = done.len();
        for (&id, deps) in &graph {
            if deps.iter().all(|d| done.contains(d)) {
                done.insert(id);
            }
        }
        if before == done.len() {
            return Err(Error::Cycle);
        }
    }
    if !graph.contains_key("probe") || incoming.contains("probe") {
        return Err(Error::Relationship);
    }
    // A finite DAG with one source has no unreachable components.
    if incoming.len() + 1 != graph.len() {
        return Err(Error::Relationship);
    }
    Ok(Reviewed(parsed))
}
