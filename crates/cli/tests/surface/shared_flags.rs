// codechi:test zut
use super::support::Scratch;

#[test]
fn describe() {
    let scratch = Scratch::new();
    let output = scratch.command().arg("--describe").output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let text = std::str::from_utf8(&output.stdout).unwrap();
    assert!(text.ends_with('\n'));
    assert_eq!(text.lines().count(), 1);
    assert!(text.starts_with("ccxiu: "));
    assert!(text.trim_end().len() > "ccxiu: ".len());
}

#[test]
fn version() {
    let scratch = Scratch::new();
    let output = scratch.command().arg("--version").output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(std::str::from_utf8(&output.stdout).unwrap(), concat!("ccxiu ", env!("CARGO_PKG_VERSION"), "\n"));
}

#[test]
fn help() {
    let scratch = Scratch::new();
    let output = scratch.command().arg("--help").output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let text = std::str::from_utf8(&output.stdout).unwrap();
    for command in ["edit", "edit-file", "write", "rename", "move", "inline", "delete", "batch", "undo"] {
        assert!(text.lines().any(|line| line.split_whitespace().any(|word| word == command)), "missing {command}: {text}");
    }
    for code in ["  3 ", "  4 ", "  5 "] {
        assert!(text.lines().any(|line| line.starts_with(code)), "missing exit {code}: {text}");
    }
    assert_eq!(text.lines().last(), Some("next: ccxiu --json <command> ... to get one JSON answer"));
}
