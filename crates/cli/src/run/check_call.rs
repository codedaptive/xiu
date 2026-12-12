use super::CheckedCall;
use crate::args::{UsageError, Verb, VerbCall};
use crate::batch_verbs::read_batch_items;
use crate::file_verbs::request_json;
use edits::TingClient;

pub fn check_call(call: &VerbCall, ting: &dyn TingClient) -> Result<CheckedCall, UsageError> {
    let usage = |error: serde_json::Error| UsageError { message: error.to_string() };
    match call.verb {
        Verb::EditFile => serde_json::from_value(request_json(call)).map(CheckedCall::EditFile).map_err(usage),
        Verb::Write => serde_json::from_value(request_json(call)).map(CheckedCall::Write).map_err(usage),
        Verb::Batch => read_batch_items(call).map(CheckedCall::Batch),
        Verb::Undo => Ok(CheckedCall::Undo),
        verb => match verb.ting_part() {
            Some(part) if !ting.answers(part) => Ok(CheckedCall::Unavailable),
            _ if verb == Verb::Edit => serde_json::from_value(request_json(call)).map(CheckedCall::Edit).map_err(usage),
            _ => Err(UsageError { message: format!("`{}` is not in this build yet", verb.cli_name()) }),
        },
    }
}
