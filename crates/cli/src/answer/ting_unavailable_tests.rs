use super::{ting_unavailable, Answer, Outcome};
use crate::args::Verb;

#[test]
fn ting_unavailable_answers_unavailable_naming_the_command() {
    let rows = [
        (
            Verb::Edit,
            "Code Chi Ting is not available to ccxiu yet, so `edit` cannot find the symbol; nothing was written.",
        ),
        (
            Verb::Delete,
            "Code Chi Ting is not available to ccxiu yet, so `delete` cannot find the symbol; nothing was written.",
        ),
    ];
    for (verb, reason) in rows {
        let expected = Answer {
            verb,
            outcome: Outcome::Unavailable,
            files: Vec::new(),
            batch_id: None,
            reason: Some(reason.to_string()),
            candidates: Vec::new(),
            recovered: None,
            next: "retry once ccxiu reaches Code Chi Ting; nothing was written".to_string(),
            tokens_saved: 0,
        };
        assert_eq!(ting_unavailable(verb), expected, "{verb:?}");
    }
}
