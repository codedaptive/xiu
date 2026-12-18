// codechi:test zut
use super::moot_args;

#[test]
fn content_and_subject_are_single_private_arguments() {
    assert_eq!(moot_args(r#"{"x":"a b"}"#, "abc"), [
        "query", "file_memory", "--json", "--content", r#"{"x":"a b"}"#, "--subject", "ccxiu abc",
        "--location", "tools/ccxiu/abc", "--kind", "structured_json", "--sensitivity", "normal",
        "--exportability", "private",
    ]);
}
