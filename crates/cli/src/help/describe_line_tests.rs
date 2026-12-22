// codechi:test zut
use super::describe_line;

#[test]
fn describe_line_is_the_tool_and_its_purpose() {
    assert_eq!(
        describe_line(),
        "ccxiu: change source code by name: edit, rename, move, inline or delete code across files, written whole or not \
         at all; stats sums the tokens saved"
    );
}
