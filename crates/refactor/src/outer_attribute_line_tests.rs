// codechi:test zit
use crate::attribute_line::AttributeLine::{Other, Parted, Whole};
use crate::outer_attribute_line::outer_attribute_line;

#[test]
fn outer_attribute_line_rows() {
    let rows = [
        ("#[a]", Whole),
        ("#[a] #[b]", Whole),
        (r#"#[doc = "]"]"#, Whole),
        ("#[a([1, 2])]", Whole),
        ("#[a] fn f() {}", Other),
        ("#![deny(x)]", Other),
        ("#[a] let x = [1]", Other),
        ("[a, b]", Other),
        ("let a = v[0]", Other),
        ("#[cfg(any(", Parted),
        ("#[a] #[b(", Parted),
        ("test))]", Parted),
        ("]", Parted),
        ("#[a[b]", Parted),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(code, expected)| {
            let actual = outer_attribute_line(code);
            (actual != expected).then(|| format!("row {code:?}: {actual:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
