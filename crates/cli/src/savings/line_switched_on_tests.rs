// codechi:test zut
use super::line_switched_on;

/// The variable, the config's `savings_line` and the plain session.
type Inputs<'a> = (Option<&'a str>, Option<bool>, Option<&'a str>);

#[test]
fn line_switched_on_takes_the_first_rule_that_decides() {
    let rows: [(Inputs, bool); 13] = [
        // Nothing set: off.
        ((None, None, None), false),
        // The variable decides over everything after it.
        ((Some("1"), None, None), true),
        ((Some("1"), Some(false), None), true),
        ((Some("0"), Some(true), None), false),
        ((Some("0"), None, Some("s1")), false),
        // Any other value of the variable falls through to the config.
        ((Some("yes"), Some(true), None), true),
        ((Some(""), Some(false), Some("s1")), false),
        ((Some("2"), None, None), false),
        // The config decides over the session.
        ((None, Some(true), None), true),
        ((None, Some(false), Some("s1")), false),
        // A session alone turns it on; a variable that falls through leaves the session to decide.
        ((None, None, Some("s1")), true),
        ((Some("true"), None, Some("s1")), true),
        ((Some("off"), None, None), false),
    ];
    for ((variable, config, session), want) in rows {
        assert_eq!(line_switched_on(variable, config, session), want, "{variable:?} {config:?} {session:?}");
    }
}
