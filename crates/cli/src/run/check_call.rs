use super::CheckedCall;
use crate::args::{UsageError, Verb, VerbCall};
use crate::batch_verbs::read_batch_items;
use crate::file_verbs::request_json;
use edits::TingClient;

/// Every usage check of `call`, reading nothing in the repository, so a call that fails one changes nothing. An
/// `edit-file` or `write` request the edits crate will not read (such as edit-file's base_hash `absent`) and a
/// `batch` item that cannot be read are usage errors; a batch's `edit` items are answered when it runs, after
/// recovery and its path checks (`check_item_paths`). A symbol command is `Unavailable` while `ting` does not
/// answer the part it needs, and a usage error when it does (not in this build yet). `stats` never reaches here:
/// `run_main` and `serve --mcp` answer it from the savings log first.
pub fn check_call(call: &VerbCall, ting: &dyn TingClient) -> Result<CheckedCall, UsageError> {
    let usage = |error: serde_json::Error| UsageError { message: error.to_string() };
    match call.verb {
        Verb::EditFile => serde_json::from_value(request_json(call)).map(CheckedCall::EditFile).map_err(usage),
        Verb::Write => serde_json::from_value(request_json(call)).map(CheckedCall::Write).map_err(usage),
        Verb::Batch => read_batch_items(call).map(CheckedCall::Batch),
        Verb::Undo => Ok(CheckedCall::Undo),
        verb => match verb.ting_part() {
            Some(part) if !ting.answers(part) => Ok(CheckedCall::Unavailable),
            _ => Err(UsageError { message: format!("`{}` is not in this build yet", verb.cli_name()) }),
        },
    }
}
