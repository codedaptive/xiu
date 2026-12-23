// codechi:test zit
use crate::after_outer_attributes::after_outer_attributes;

#[test]
fn after_outer_attributes_rows() {
    let mut failures = Vec::new();
    for (input, expected) in [
        ("pub(crate) fn f() {}", "pub(crate) fn f() {}"),
        ("fn f() {}", "fn f() {}"),
        ("  #[inline] pub fn f() {}", "pub fn f() {}"),
        ("#[inline] pub fn f() {}", "pub fn f() {}"),
        ("#[inline] #[cfg(feature = \"x\")] pub(crate) fn f() {}", "pub(crate) fn f() {}"),
        ("#[doc = \"a]\"] pub fn f() {}", "pub fn f() {}"),
        ("#[inline] fn f() {}", "fn f() {}"),
        ("#[doc = r#\"a\"]\"#] pub fn f() {}", "pub fn f() {}"),
        ("#[cfg(any(a[0]))] pub fn f() {}", "pub fn f() {}"),
        ("#[x(']')] pub fn f() {}", "pub fn f() {}"),
        ("#[x('[')] pub fn f() {}", "pub fn f() {}"),
        ("#[x('\"')] pub fn f() {}", "pub fn f() {}"),
        ("#[x('\\'')] pub fn f() {}", "pub fn f() {}"),
        ("#[x(b'\"')] pub fn f() {}", "pub fn f() {}"),
        ("#[doc = r\"\\\"] pub fn f() {}", "pub fn f() {}"),
        ("#[doc = r##\"a\"#]\"##] pub fn f() {}", "pub fn f() {}"),
        ("#[x(br#\"a\"]\"#)] pub fn f() {}", "pub fn f() {}"),
        ("#[x(&'a u8)] pub fn f() {}", "pub fn f() {}"),
        ("#[x(r#type)] pub fn f() {}", "pub fn f() {}"),
        ("#[x('\\''('['))] pub fn f() {}", "pub fn f() {}"),
        ("#[doc = \"a] pub fn f() {}", "#[doc = \"a] pub fn f() {}"),
        ("#[cfg(test)", "#[cfg(test)"),
        ("#[inline] #[doc = \"a] pub fn f() {}", "#[doc = \"a] pub fn f() {}"),
    ] {
        let actual = after_outer_attributes(input);
        if actual != expected {
            failures.push((input, expected, actual));
        }
    }
    assert!(failures.is_empty(), "(input, expected, actual): {failures:#?}");
}
