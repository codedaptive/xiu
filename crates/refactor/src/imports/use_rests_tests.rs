// codechi:test zut
use super::use_rests;

#[test]
fn use_rests_rows() {
    for (code, expected) in [
        ("use a;", vec![" a;"]),
        ("use\ta;", vec!["\ta;"]),
        ("use{a};", vec!["{a};"]),
        ("pub(crate)use a;", vec![" a;"]),
        ("  use a;", vec![" a;"]),
        ("éuse a;", vec![]),
        ("fn f() {use super::x;}", vec![" super::x;}"]),
        ("use crate::a;use super::b;", vec![" crate::a;use super::b;", " super::b;"]),
        ("reuse a;", vec![]),
        ("user a;", vec![]),
        ("use_x;", vec![]),
        ("use crate::a; use super::b;", vec![" crate::a; use super::b;", " super::b;"]),
    ] {
        assert_eq!(use_rests(code).collect::<Vec<_>>(), expected, "{code:?}");
    }
}
