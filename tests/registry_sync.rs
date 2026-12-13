use atto_help::{parse, verify_snapshot, REGISTRY};
use std::{fs::File, io::Read};

#[test]
fn each_row_change_is_detected() {
    assert!(verify_snapshot(REGISTRY).is_ok());
    let rows: Vec<_> = REGISTRY.lines().collect();
    assert_eq!(rows.len(), 22);
    assert_eq!(atto_help::lookup(&parse(REGISTRY).unwrap(), "docs").unwrap().status, atto_help::Status::Proposal);
    for (i, row) in rows.iter().enumerate() {
        let mut changed = rows.clone();
        changed.remove(i);
        let deleted = changed.join("\n") + "\n";
        assert!(parse(&deleted).is_ok());
        assert!(verify_snapshot(&deleted).is_err());

        let fields: Vec<_> = row.split('\t').collect();
        let replacement = if fields[1] == "proposal" { "source" } else { "proposal" };
        let modified = format!("{}\t{}\t{}", fields[0], replacement, fields[2]);
        let mut changed = rows.clone();
        changed[i] = &modified;
        let changed = changed.join("\n") + "\n";
        assert!(parse(&changed).is_ok());
        assert!(verify_snapshot(&changed).is_err());

        let modified = format!("{row} EXTRA");
        let mut changed = rows.clone();
        changed[i] = &modified;
        let changed = changed.join("\n") + "\n";
        assert!(parse(&changed).is_ok());
        assert!(verify_snapshot(&changed).is_err());
    }
    assert!(verify_snapshot(&REGISTRY.replace('\n', "\r\n")).is_err());
    assert!(verify_snapshot(REGISTRY.trim_end_matches('\n')).is_err());
    assert!(verify_snapshot("").is_err());
    assert!(parse(&"x".repeat(65537)).is_err());
}

#[test]
#[ignore = "requires explicitly supplied exact spec checkout; no network access"]
fn exact_canonical_checkout() {
    let path = std::env::var_os("ATTO_CANONICAL_REGISTRY")
        .expect("ATTO_CANONICAL_REGISTRY must identify the canonical registry file");
    let file = File::open(path).expect("canonical registry must be readable");
    assert!(file.metadata().unwrap().is_file(), "canonical registry must be a regular file");
    let mut bytes = Vec::new();
    file.take(65537).read_to_end(&mut bytes).expect("read canonical registry");
    assert!(bytes.len() <= 65536, "canonical registry exceeds size limit");
    let text = std::str::from_utf8(&bytes).expect("canonical registry must be UTF-8");
    verify_snapshot(text).expect("canonical and embedded registry must be byte-identical");
}
