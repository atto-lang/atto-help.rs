use std::process::Command;
fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_atto-help")).args(args).output().unwrap()
}
#[test]
fn exact_status_and_no_false_success() {
    let result = run(&["format"]);
    assert!(result.status.success());
    assert_eq!(result.stdout, b"[extension] atto format ARGS...\n");
    assert!(result.stderr.is_empty());
    let proposal = run(&["docs"]);
    assert!(proposal.status.success());
    assert_eq!(proposal.stdout, b"[proposal] atto docs [--markdown]\n");
    for args in [&["unknown"][..], &["check", "--bad"][..], &["CHECK"][..]] {
        let result = run(args);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(!result.stderr.is_empty());
    }
}
#[test]
fn list_and_single_match() {
    let list = run(&[]);
    let one = run(&["check"]);
    assert!(list.status.success() && one.status.success());
    let list = String::from_utf8(list.stdout).unwrap();
    let one = String::from_utf8(one.stdout).unwrap();
    assert_eq!(list.lines().filter(|line| *line == one.trim_end()).count(), 1);
}
