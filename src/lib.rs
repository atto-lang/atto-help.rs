//! Read-only, source-observed command inventory. No component is launched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status { Source, Extension, Proposal }

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Extension => "extension",
            Self::Proposal => "proposal",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<'a> {
    pub name: &'a str,
    pub status: Status,
    pub usage: &'a str,
}

pub const REGISTRY: &str = include_str!("../registry/commands.tsv");

pub fn parse(input: &str) -> Result<Vec<Entry<'_>>, &'static str> {
    if input.is_empty() || input.len() > 65536 || !input.ends_with('\n') || input.as_bytes().contains(&b'\r') {
        return Err("invalid registry size or termination");
    }
    let mut entries = Vec::new();
    let mut previous = "";
    for line in input.lines() {
        let mut parts = line.split('\t');
        let name = parts.next().ok_or("missing name")?;
        let status = match parts.next() {
            Some("source") => Status::Source,
            Some("extension") => Status::Extension,
            Some("proposal") => Status::Proposal,
            _ => return Err("unknown status"),
        };
        let usage = parts.next().ok_or("missing usage")?;
        if parts.next().is_some() || name.is_empty() || name.len() > 64 ||
            !name.as_bytes()[0].is_ascii_lowercase() ||
            !name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') ||
            name <= previous || !usage.bytes().all(|b| (32..=126).contains(&b)) {
            return Err("invalid or duplicate command record");
        }
        let prefix = format!("atto {name}");
        if usage != prefix && !usage.strip_prefix(&prefix).is_some_and(|s| s.starts_with(' ')) {
            return Err("usage does not match command");
        }
        previous = name;
        entries.push(Entry { name, status, usage });
    }
    if entries.is_empty() { return Err("empty registry"); }
    Ok(entries)
}

/// Check a supplied canonical snapshot without fetching anything or executing tools.
pub fn verify_snapshot(canonical: &str) -> Result<(), &'static str> {
    parse(canonical)?;
    parse(REGISTRY)?;
    if canonical != REGISTRY {
        return Err("canonical registry differs from embedded snapshot");
    }
    Ok(())
}

pub fn lookup<'a>(entries: &[Entry<'a>], name: &str) -> Option<Entry<'a>> {
    entries.binary_search_by(|entry| entry.name.cmp(name)).ok().map(|i| entries[i].clone())
}

pub fn render(entry: &Entry<'_>) -> String {
    format!("[{}] {}\n", entry.status.label(), entry.usage)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventory_roundtrip_and_lookup() {
        let entries = parse(REGISTRY).unwrap();
        for entry in &entries {
            assert_eq!(lookup(&entries, entry.name).as_ref(), Some(entry));
            assert!(render(entry).starts_with(&format!("[{}]", entry.status.label())));
        }
        for absent in ["", "CHECK", "che", "check-extra", "--help"] {
            assert!(lookup(&entries, absent).is_none());
        }
        assert_eq!(lookup(&entries, "format").unwrap().status, Status::Extension);
        assert_eq!(lookup(&entries, "help").unwrap().status, Status::Source);
    }
    #[test]
    fn reject_invalid_registry() {
        for input in ["", "a\tsource\tatto a", "a\tpassed\tatto a\n",
            "a\tsource\tatto b\n", "a\tsource\tatto ab\n",
            "b\tsource\tatto b\na\tsource\tatto a\n",
            "a\tsource\tatto a\tmore\n", "a\tsource\tatto a\u{1b}\n",
            "-a\tsource\tatto -a\n"] {
            assert!(parse(input).is_err(), "{input:?}");
        }
        assert!(parse("a\tsource\tatto a\na\tproposal\tatto a\n").is_err());
    }
}
