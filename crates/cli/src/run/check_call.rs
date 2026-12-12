use super::CheckedCall;
use crate::args::{UsageError, Verb, VerbCall};
use crate::batch_verbs::read_batch_items;
use crate::file_verbs::request_json;
use edits::TingClient;

pub fn check_call(call: &VerbCall, ting: &dyn TingClient) -> Result<CheckedCall, UsageError> {
    let usage = |error: serde_json::Error| UsageError { message: error.to_string() };
    if call.verb.ting_parts().iter().any(|&part| !ting.answers(part)) {
        return Ok(CheckedCall::Unavailable);
    }
    match call.verb {
        Verb::EditFile => serde_json::from_value(request_json(call)).map(CheckedCall::EditFile).map_err(usage),
        Verb::Write => serde_json::from_value(request_json(call)).map(CheckedCall::Write).map_err(usage),
        Verb::Batch => read_batch_items(call).map(CheckedCall::Batch),
        Verb::Undo => Ok(CheckedCall::Undo),
        Verb::Edit => serde_json::from_value(request_json(call)).map(CheckedCall::Edit).map_err(usage),
        Verb::Rename => Ok(CheckedCall::Rename(crate::symbol_verbs::RenameRequest {
            symbol: call.args["symbol"].as_str().unwrap_or_default().to_owned(),
            new_name: call.args["new_name"].as_str().unwrap_or_default().to_owned(),
            dry_run: call.dry_run,
        })),
        Verb::Move => Ok(CheckedCall::Move(crate::symbol_verbs::MoveRequest {
            symbol: call.args["symbol"].as_str().unwrap_or_default().to_owned(),
            target_path: call.args["target_path"].as_str().unwrap_or_default().to_owned(),
            dry_run: call.dry_run,
        })),
        Verb::Inline => Ok(CheckedCall::Inline(crate::symbol_verbs::InlineRequest {
            symbol: call.args["symbol"].as_str().unwrap_or_default().to_owned(),
            delete: call.args.get("delete").and_then(serde_json::Value::as_bool).unwrap_or(false),
            dry_run: call.dry_run,
        })),
        Verb::Delete => Ok(CheckedCall::Delete(delete_request(call))),
        verb => Err(UsageError { message: format!("`{}` is not in this build yet", verb.cli_name()) }),
    }
}

fn delete_request(call: &VerbCall) -> crate::symbol_verbs::DeleteRequest {
    use refactor::CascadeMode;
    crate::symbol_verbs::DeleteRequest {
        symbol: call.args["symbol"].as_str().unwrap_or_default().to_owned(),
        cascade: match call.args.get("cascade").and_then(serde_json::Value::as_str) {
            Some("preview") => CascadeMode::Preview,
            Some("apply") => CascadeMode::Apply,
            _ => CascadeMode::Off,
        },
        allow_test_callers: call.args.get("allow_test_callers").and_then(serde_json::Value::as_bool).unwrap_or(false),
        dry_run: call.dry_run,
    }
}
