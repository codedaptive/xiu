// codechi:test zit
//! Kept::with_sides builds the Kept its batch id (a &str or a String), paths and sides name.

use super::{Kept, KeptOp, KeptSide};
use std::path::PathBuf;

#[test]
fn kept_with_sides() {
    let side = || KeptSide { path: "out/a.txt".into(), link: true, op: KeptOp::Delete };
    let cases = [
        ("str", Kept::with_sides("ab12", vec!["out/a.txt".into()], vec![side()])),
        ("string", Kept::with_sides(String::from("ab12"), vec![PathBuf::from("out/a.txt")], vec![side()])),
    ];
    for (name, kept) in cases {
        assert_eq!(
            kept,
            Kept {
                batch_id: "ab12".to_string(),
                paths: vec![PathBuf::from("out/a.txt")],
                sides: vec![KeptSide { path: PathBuf::from("out/a.txt"), link: true, op: KeptOp::Delete }],
            },
            "{name}"
        );
    }
}
