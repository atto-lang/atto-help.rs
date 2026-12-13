use atto_help::{lookup, parse, render};
#[test]
fn finite_registry_worlds() {
    let keys = ["a", "b", "c", "d", "e"];
    let statuses = ["source", "extension", "proposal"];
    let mut worlds = 0;
    for mask in 1u32..32 {
        let names: Vec<_> = keys.iter().copied().enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0).map(|(_, k)| k).collect();
        for assignment in 0..3usize.pow(names.len() as u32) {
            worlds += 1;
            let mut n = assignment;
            let mut rows = Vec::new();
            for name in &names {
                rows.push(format!("{name}\t{}\tatto {name}\n", statuses[n % 3]));
                n /= 3;
            }
            let input = rows.concat();
            let entries = parse(&input).unwrap();
            for key in keys.into_iter().chain(["", "aa", "z"]) {
                let expected = entries.iter().find(|entry| entry.name == key);
                let got = lookup(&entries, key);
                assert_eq!(got.as_ref(), expected);
                if let Some(entry) = got {
                    assert!(render(&entry).starts_with(&format!("[{}]", entry.status.label())));
                }
            }
            for i in 0..rows.len() {
                let mut duplicate = rows.clone();
                duplicate.insert(i, rows[i].clone());
                assert!(parse(&duplicate.concat()).is_err());
                if i > 0 {
                    let mut swapped = rows.clone();
                    swapped.swap(i - 1, i);
                    assert!(parse(&swapped.concat()).is_err());
                }
            }
        }
    }
    assert_eq!(worlds, 1023);
}
