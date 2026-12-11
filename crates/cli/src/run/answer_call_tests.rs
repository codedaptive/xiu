use super::answer_call;
use crate::answer::Outcome;
use crate::args::{Verb, VerbCall};
use edits::TingClient;
use std::path::Path;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, SymbolAnswer, TingError};

/// A Ting that answers no part.
struct NoTing;

impl TingClient for NoTing {
    fn answers(&self, _part: Part) -> bool {
        false
    }

    fn parse_check(&self, _repo: &Path, _path: &str, _content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        Err(TingError::NotAvailable)
    }

    fn changed(&self, _repo: &Path, _paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        Err(TingError::NotAvailable)
    }

    fn symbol(&self, _repo: &Path, _id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        Err(TingError::NotAvailable)
    }
}

fn unavailable(name: &str) -> (Outcome, String, usize) {
    (
        Outcome::Unavailable,
        format!(
            "Code Chi Ting is not available, or does not answer what `{name}` needs, so it cannot find the symbol; \
             nothing was written."
        ),
        0,
    )
}

#[test]
fn answer_call_answers_symbol_verbs_unavailable_without_ting() {
    let rows = [
        (Verb::Edit, unavailable("edit")),
        (Verb::Rename, unavailable("rename")),
        (Verb::Move, unavailable("move")),
        (Verb::Inline, unavailable("inline")),
        (Verb::Delete, unavailable("delete")),
    ];
    // The `_within` recovery canonicalises the repository, so the call needs a real (empty) folder.
    let repo = std::env::temp_dir().join(format!("xiu-answer-call-{}", std::process::id()));
    std::fs::create_dir(&repo).unwrap();
    for (verb, want) in rows {
        let call = VerbCall { verb, dry_run: false, args: serde_json::Map::new() };
        let answer = answer_call(&call, &repo, None, &NoTing).unwrap_or_else(|error| panic!("{verb:?}: {error:?}"));
        assert_eq!((answer.outcome, answer.reason.unwrap_or_default(), answer.recovered.len()), want, "{verb:?}");
    }
    std::fs::remove_dir(&repo).unwrap();
}
