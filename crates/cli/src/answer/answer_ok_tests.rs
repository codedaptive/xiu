// codechi:test zit
use super::{Answer, Outcome};
use crate::args::Verb;

#[test]
fn ok_is_true_for_written_and_planned_only() {
    let rows = [
        (Outcome::Written, true),
        (Outcome::Planned, true),
        (Outcome::Refused, false),
        (Outcome::Stale, false),
        (Outcome::Unavailable, false),
        (Outcome::Failed, false),
    ];
    for (outcome, ok) in rows {
        let answer = Answer {
            verb: Verb::Edit,
            outcome,
            files: Vec::new(),
            batch_id: None,
            reason: None,
            candidates: Vec::new(),
            unverified: Vec::new(),
            chain: Vec::new(),
            removed: Vec::new(),
            recovered: Vec::new(),
            kept: Vec::new(),
            next: String::new(),
            tokens_saved: 0,
            repeated: false,
            kind: None,
            ting_told: true,
            parse_checked: true,
        };
        assert_eq!(answer.ok(), ok, "{outcome:?}");
    }
}
