// codechi:test zit
//! Kept::new builds the Kept its batch id (a &str or a String) and paths name.

use super::Kept;
use std::path::PathBuf;

#[test]
fn kept_new() {
    let cases = [
        ("str", Kept::new("ab12", vec!["out/a.txt".into()])),
        ("string", Kept::new(String::from("ab12"), vec![PathBuf::from("out/a.txt")])),
    ];
    for (name, kept) in cases {
        assert_eq!(kept, Kept { batch_id: "ab12".to_string(), paths: vec![PathBuf::from("out/a.txt")], sides: vec![] }, "{name}");
    }
}
