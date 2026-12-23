// codechi:test zut
use super::Outcome;

#[test]
fn outcome_from_edits_maps_each_outcome_to_its_namesake() {
    let rows = [
        (edits::Outcome::Written, Outcome::Written),
        (edits::Outcome::Planned, Outcome::Planned),
        (edits::Outcome::Refused, Outcome::Refused),
        (edits::Outcome::Stale, Outcome::Stale),
        (edits::Outcome::Unavailable, Outcome::Unavailable),
    ];
    for (outcome, expected) in rows {
        assert_eq!(Outcome::from(outcome), expected, "{outcome:?}");
    }
}
