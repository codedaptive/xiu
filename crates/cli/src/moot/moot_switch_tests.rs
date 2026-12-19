// codechi:test zut
use super::moot_switch;

#[test]
fn variable_precedes_config_then_off() {
    for (var, config, expected) in [
        (Some("1"), Some(false), true), (Some("0"), Some(true), false),
        (Some("yes"), Some(true), true), (None, Some(false), false), (None, None, false),
    ] {
        assert_eq!(moot_switch(var, config), expected, "{var:?} {config:?}");
    }
}
