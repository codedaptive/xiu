// codechi:test zut
use crate::language::Language::Python;
use super::free_identifier_strings::free_identifier_strings;

#[test]
fn free_identifier_strings_passes_a_refusal_through() {
    assert_eq!(free_identifier_strings("a + b # c", Python), Err("a comment".into()));
}
