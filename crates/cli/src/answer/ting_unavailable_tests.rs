use super::{ting_unavailable, Answer, Outcome};
use crate::args::Verb;

#[test]
fn ting_unavailable_answers_unavailable_naming_the_command() {
    let rows = [
        (
            Verb::Edit,
            "Code Chi Ting is not available, or does not answer what `edit` needs, so it cannot find the symbol; \
             nothing was written.",
        ),
        (
            Verb::Delete,
            "Code Chi Ting is not available, or does not answer what `delete` needs, so it cannot find the symbol; \
             nothing was written.",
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
            next: "install or update ccting so it answers what this command needs, then run it again; \
                   nothing was written"
                .to_string(),
            tokens_saved: 0,
        };
        assert_eq!(ting_unavailable(verb), expected, "{verb:?}");
    }
}
