use super::answer_call;
use crate::answer::{Answer, Outcome};
use crate::args::{UsageError, Verb, VerbCall};
use edits::TingClient;
use std::path::Path;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, TingError};

/// A Ting that answers every part, or none.
struct FakeTing {
    answers: bool,
}

impl TingClient for FakeTing {
    fn answers(&self, _part: Part) -> bool {
        self.answers
    }

    fn parse_check(&self, _repo: &Path, _path: &str, _content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        Err(TingError::NotAvailable)
    }

    fn changed(&self, _repo: &Path, _paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        Err(TingError::NotAvailable)
    }
}

fn unavailable(name: &str) -> Result<(Outcome, String), UsageError> {
    Ok((
        Outcome::Unavailable,
        format!(
            "Code Chi Ting is not available, or does not answer what `{name}` needs, so it cannot find the symbol; \
             nothing was written."
        ),
    ))
}

fn usage(message: &str) -> Result<(Outcome, String), UsageError> {
    Err(UsageError { message: message.to_string() })
}

#[test]
fn answer_call_answers_symbol_verbs_by_ting_and_refuses_batch_and_undo() {
    let rows = [
        (Verb::Edit, false, unavailable("edit")),
        (Verb::Rename, false, unavailable("rename")),
        (Verb::Move, false, unavailable("move")),
        (Verb::Inline, false, unavailable("inline")),
        (Verb::Delete, false, unavailable("delete")),
        (Verb::Edit, true, usage("`edit` is not in this build yet")),
        (Verb::Rename, true, usage("`rename` is not in this build yet")),
        (Verb::Move, true, usage("`move` is not in this build yet")),
        (Verb::Inline, true, usage("`inline` is not in this build yet")),
        (Verb::Delete, true, usage("`delete` is not in this build yet")),
        (Verb::Batch, true, usage("`batch` is not in this build yet: it comes with the files crate's batch record")),
        (Verb::Undo, false, usage("`undo` is not in this build yet: it comes with the files crate's batch record")),
    ];
    for (verb, answers, want) in rows {
        let call = VerbCall { verb, dry_run: false, args: serde_json::Map::new() };
        let got = answer_call(&call, Path::new("/nowhere"), &FakeTing { answers })
            .map(|answer: Answer| (answer.outcome, answer.reason.unwrap_or_default()));
        assert_eq!(got, want, "{verb:?}, ting answers: {answers}");
    }
}
