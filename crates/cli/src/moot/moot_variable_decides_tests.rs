// codechi:test zut
use super::moot_variable_decides;

#[test]
fn only_zero_and_one_decide() {
    for (value, expected) in [(Some("0"), Some(false)), (Some("1"), Some(true)), (Some("true"), None), (None, None)] {
        assert_eq!(moot_variable_decides(value), expected, "{value:?}");
    }
}
