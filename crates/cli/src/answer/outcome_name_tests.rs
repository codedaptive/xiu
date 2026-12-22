// codechi:test zut
use super::Outcome;

#[test]
fn name_gives_each_outcomes_word() {
    let rows = [
        (Outcome::Written, "written"),
        (Outcome::Planned, "planned"),
        (Outcome::Refused, "refused"),
        (Outcome::Stale, "stale"),
        (Outcome::Unavailable, "unavailable"),
        (Outcome::Failed, "failed"),
    ];
    for (outcome, word) in rows {
        assert_eq!(outcome.name(), word, "{outcome:?}");
    }
}
