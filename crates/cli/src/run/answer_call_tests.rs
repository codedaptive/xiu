use super::answer_call;
use crate::answer::Outcome;
use crate::args::{UsageError, Verb, VerbCall};

#[test]
fn answer_call_answers_symbol_verbs_unavailable_and_refuses_file_verbs() {
    let rows = [
        (Verb::Rename, Ok("Code Chi Ting is not available to ccxiu yet, so `rename` cannot find the symbol; nothing was written.")),
        (Verb::Edit, Ok("Code Chi Ting is not available to ccxiu yet, so `edit` cannot find the symbol; nothing was written.")),
        (Verb::EditFile, Err("`edit-file` is not in this build yet: it comes with the files and edits crates")),
        (Verb::Write, Err("`write` is not in this build yet: it comes with the files and edits crates")),
        (Verb::Batch, Err("`batch` is not in this build yet: it comes with the files and edits crates")),
        (Verb::Undo, Err("`undo` is not in this build yet: it comes with the files and edits crates")),
    ];
    for (verb, expected) in rows {
        let call = VerbCall { verb, dry_run: false, args: serde_json::Map::new() };
        match (answer_call(&call), expected) {
            (Ok(answer), Ok(reason)) => {
                assert_eq!(answer.outcome, Outcome::Unavailable, "{verb:?}");
                assert_eq!(answer.reason.as_deref(), Some(reason), "{verb:?}");
                assert!(answer.files.is_empty(), "{verb:?}");
            }
            (Err(error), Err(message)) => {
                assert_eq!(error, UsageError { message: message.to_string() }, "{verb:?}")
            }
            (got, _) => panic!("{verb:?}: {got:?}"),
        }
    }
}
