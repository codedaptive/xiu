// codechi:test zut
use super::moved_start_line;

#[test]
fn adjacent_outer_lines() {
    for (lines, expected) in [
        (vec!["/// doc", "  #[cfg(test)]", "fn f() {}"], 1),
        (vec!["/// doc", "", "fn f() {}"], 3),
        (vec!["# note", "@first", " @second", "def f():"], 2),
        (vec!["//! inner", "#![allow(unused)]", "pub fn f() {}"], 3),
    ] {
        assert_eq!(moved_start_line(&lines, lines.len()), expected, "{lines:?}");
    }
}
