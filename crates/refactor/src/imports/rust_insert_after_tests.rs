// codechi:test zut

use super::rust_insert_after::rust_insert_after;

#[test]
fn rust_insert_after_rows() {
    let rows: [(&str, &[&str], usize); 35] = [
        (
            "block comment nested open across lines",
            &["/* a /* b", "c */ */", "//! Docs.", "fn main() {}"],
            3,
        ),
        ("outer doc block comment", &["/** outer", "*/", "fn main() {}"], 0),
        ("block comment never closes", &["/* open", "still open"], 0),
        ("bracket and block comment both open across lines", &["#![a([", "1] /* x", "y */ )]"], 3),
        ("block comment inside an open attribute", &["#![a( /* x", "y */ )]", "fn f() {}"], 2),
        ("nested bracket across lines", &["#![a([", "1]", ")]"], 3),
        ("code after inner attribute", &["#![a] fn f() {}", "//! late"], 1),
        ("code before trailing block", &["#![a] fn f() {} /*", "*/", "//! late"], 1),
        ("empty", &[], 0),
        ("inner doc then fn", &["//! Docs.", "fn main() {}"], 1),
        (
            "license, doc, blank, attribute",
            &["// license", "//! doc", "", "#![allow(x)]", "fn main() {}"],
            4,
        ),
        (
            "attribute over several lines",
            &["//! doc", "#![cfg_attr(", "  x,", "  y)]", "", "fn main() {}"],
            4,
        ),
        (
            "inner block comment over lines",
            &["/*! Docs", "   more */", "/* plain */", "fn main() {}"],
            2,
        ),
        ("plain fn first", &["fn main() {}", "//! late"], 0),
        ("plain comments only", &["// license", "", "struct S;"], 0),
        ("attribute the lines end inside", &["//! doc", "#![cfg_attr(", "  x,"], 1),
        ("inner attribute with a trailing comment", &["#![deny(x)] // c", "fn main() {}"], 1),
        ("inner attribute with a trailing block comment", &["//! Docs.", "#![deny(x)] /* c */", "fn main() {}"], 2),
        ("inner attribute after a block comment", &["/* c */ #![deny(x)]", "fn main() {}"], 1),
        ("inner attribute after a block comment closes", &["/* a", "b */ #![deny(x)]", "fn main() {}"], 2),
        (
            "second block comment before an inner attribute",
            &["/* a */ /* b */ #![deny(x)]", "fn main() {}"],
            1,
        ),
        ("inner doc after a block comment", &["/* a */ //! Docs.", "fn main() {}"], 1),
        ("inner block comment after a block comment", &["/* a */ /*! b */", "fn main() {}"], 1),
        (
            "inner block comment over lines after a block comment",
            &["/* a */ /*! b", "c */", "fn main() {}"],
            2,
        ),
        ("attribute's trailing block comment over lines", &["#![deny(x)] /* c", "d */", "fn main() {}"], 2),
        (
            "attribute's trailing block comment over lines, then attribute",
            &["#![deny(x)] /* c", "d */", "#![allow(y)]", "fn main() {}"],
            3,
        ),
        (
            "attribute after a block comment, its trailing comment over lines",
            &["/* a */ #![deny(x)] /* c", "d */", "fn main() {}"],
            2,
        ),
        (
            "attribute's trailing block comment never closes",
            &["#![deny(x)] /* c", "d", "#![allow(y)]", "fn main() {}"],
            0,
        ),
        ("code after a block comment", &["/* a */ fn main() {}", "#![x]", "fn"], 0),
        ("inner block comment then code on its line", &["/*! Docs. */ fn main() {}", "//! late"], 1),
        ("inner block comment over lines then code", &["/*! Docs", "more */ fn main() {}"], 2),
        ("nested block comment", &["/* a /* b */ c */", "//! Docs.", "fn main() {}"], 2),
        (
            "commented bracket inside an attribute over lines",
            &["#![doc = foo!(", "    [1] /* c */, 2", ")]", "fn main() {}"],
            3,
        ),
        (
            "block comment opener inside a string before the attribute's end",
            &["#![doc = \"a]/*\"] /* c", "d */", "#![x]", "fn main() {}"],
            3,
        ),
        (
            "nested block comment after inner attribute",
            &["#![allow(x)] /* a /* b */ ]", "use x;", "*/", "fn f() {}"],
            3,
        ),
    ];
    for (name, lines, expected) in rows {
        assert_eq!(rust_insert_after(lines), expected, "row {name:?}");
    }
}
