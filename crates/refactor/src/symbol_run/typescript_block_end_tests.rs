// codechi:test zut
use super::BlockEnd;
use super::typescript_block_end::typescript_block_end;

#[test]
fn typescript_block_end_rows() {
    use BlockEnd::{Doc, DocAfterCode, Several};
    for (case, lines, line, want) in [
        ("one-line doc", &["/** d */"][..], 1, Some(Doc { first: 1 })),
        ("multiline doc", &["/**", " * d", " */"][..], 3, Some(Doc { first: 1 })),
        ("apostrophe in tail", &["/**", " * the user's id */"][..], 2, Some(Doc { first: 1 })),
        ("URL in tail", &["/**", " * see http://a.b */"][..], 2, Some(Doc { first: 1 })),
        ("empty plain block", &["/**/"][..], 1, None),
        ("plain block", &["/* c */"][..], 1, None),
        ("doc after code", &["x(); /** d */"][..], 1, Some(DocAfterCode)),
        ("multiline plain block", &["/* a", " b */"][..], 2, Some(Several)),
        ("earlier closed block", &["/* a */", "x; /* b", " c */"][..], 3, Some(Several)),
        ("line comment after closed block", &["/* a */", "x // note */"][..], 2, None),
        ("open block after closed block", &["/* a */ /* b", "c // d */"][..], 2, Some(Several)),
        ("code", &["x = 1"][..], 1, None),
        ("line comment", &["// a */"][..], 1, None),
    ] {
        assert_eq!(typescript_block_end(lines, line), want, "{case}");
    }
}
