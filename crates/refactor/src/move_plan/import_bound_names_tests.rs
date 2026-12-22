// codechi:test zut
use super::import_bound_names;
use ting::ImportLine;

#[test]
fn aliases_win_over_path_tails() {
    let rows = [(
        ImportLine { line: 1, text: String::new(), from: Some("std".into()),
            names: vec!["cmp::max as biggest".into(), "cmp::min".into()] },
        vec![("biggest", "std::cmp::max"), ("min", "std::cmp::min")],
    )];
    for (import, expected) in rows {
        assert_eq!(import_bound_names(&import).collect::<Vec<_>>(),
            expected.into_iter().map(|(name, path)| (name, path.to_string())).collect::<Vec<_>>());
    }
}
