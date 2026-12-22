// codechi:test zut
use crate::Outcome;

#[test]
fn outcome_serialises_lowercase() {
    let rows = [
        (Outcome::Written, "written"),
        (Outcome::Planned, "planned"),
        (Outcome::Refused, "refused"),
        (Outcome::Stale, "stale"),
        (Outcome::Unavailable, "unavailable"),
    ];
    for (outcome, want) in rows {
        assert_eq!(serde_json::to_value(outcome).unwrap(), want, "{outcome:?}");
    }
}
