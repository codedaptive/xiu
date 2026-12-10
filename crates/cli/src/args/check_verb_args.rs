use serde_json::{Map, Value};

use super::{check_batch_items, Param, ParamKind, UsageError, Verb, VerbCall};

/// Checks a command's arguments by name, as the command line and MCP both give them: `dry_run` is taken out, every
/// other key must be one of the command's params with a value of its kind, and every required param is present.
pub fn check_verb_args(verb: Verb, mut args: Map<String, Value>) -> Result<VerbCall, UsageError> {
    let dry_run = match args.remove("dry_run") {
        None => false,
        Some(Value::Bool(dry_run)) => dry_run,
        Some(_) => return Err(UsageError { message: "`dry_run` must be true or false".to_string() }),
    };
    for (key, value) in &args {
        let Some(param) = verb.params().iter().find(|param| param.name == key) else {
            return Err(UsageError { message: format!("`{}` takes no argument `{key}`", verb.cli_name()) });
        };
        check_value(param, value)?;
    }
    if let Some(missing) = verb.params().iter().find(|param| param.required && !args.contains_key(param.name)) {
        return Err(UsageError { message: format!("`{}` needs the argument `{}`", verb.cli_name(), missing.name) });
    }
    Ok(VerbCall { verb, dry_run, args })
}

/// Checks one value against its param's kind.
fn check_value(param: &Param, value: &Value) -> Result<(), UsageError> {
    let wanted = match param.kind {
        ParamKind::Items => return check_batch_items(value),
        ParamKind::Text if value.is_string() => return Ok(()),
        ParamKind::Flag if value.is_boolean() => return Ok(()),
        ParamKind::Choice(allowed) if value.as_str().is_some_and(|text| allowed.contains(&text)) => return Ok(()),
        ParamKind::Text => "a string".to_string(),
        ParamKind::Flag => "true or false".to_string(),
        ParamKind::Choice(allowed) => format!("one of {}", allowed.join(", ")),
    };
    Err(UsageError { message: format!("`{}` must be {wanted}", param.name) })
}
