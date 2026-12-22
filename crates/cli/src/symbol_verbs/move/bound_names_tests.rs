// codechi:test rit
use super::bound_names;
use ting::ImportLine;

#[test]
fn aliases_win_over_path_tails() {
    let import = ImportLine { line: 1, text: String::new(), from: Some("std".into()),
        names: vec!["cmp::max as biggest".into(), "cmp::min".into()] };
    assert_eq!(bound_names(&import).collect::<Vec<_>>(), vec![
        ("biggest", "std::cmp::max".into()), ("min", "std::cmp::min".into()),
    ]);
}
