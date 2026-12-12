use serde_json::{Map, Value};

use super::{check_verb_args, ParamKind, UsageError, Verb, VerbCall};

/// Reads the words after the command into its checked arguments. Bare words fill the command's positional params in
/// order; `--<kebab-name> <value>` or `--<kebab-name>=<value>` gives a named one; `--dry-run` asks for a dry run.
pub fn read_verb_args(verb: Verb, words: &[String]) -> Result<VerbCall, UsageError> {
    let mut args = Map::new();
    let mut positionals = verb.params().iter().filter(|param| param.positional);
    let mut rest = words.iter();
    while let Some(word) = rest.next() {
        let Some(named) = word.strip_prefix("--") else {
            let param = positionals.next().ok_or_else(|| usage(format!("unexpected word `{word}`")))?;
            args.insert(param.name.to_string(), Value::String(word.clone()));
            continue;
        };
        let (flag, inline) = match named.split_once('=') {
            Some((flag, value)) => (flag, Some(value)),
            None => (named, None),
        };
        let (key, kind) = named_param(verb, flag)?;
        let value = read_value(flag, kind, inline, &mut rest)?;
        if args.insert(key, value).is_some() {
            return Err(usage(format!("`--{flag}` is given twice")));
        }
    }
    check_verb_args(verb, args)
}

/// The snake_case key and kind of a `--<flag>`; positional params are not given by name.
fn named_param(verb: Verb, flag: &str) -> Result<(String, ParamKind), UsageError> {
    if flag == "dry-run" {
        return Ok(("dry_run".to_string(), ParamKind::Flag));
    }
    verb.params()
        .iter()
        .find(|param| !param.positional && param.name.replace('_', "-") == flag)
        .map(|param| (param.name.to_string(), param.kind))
        .ok_or_else(|| usage(format!("`{}` takes no argument `--{flag}`", verb.cli_name())))
}

/// The value of `--<flag>`: the part after `=`, else the next word. A flag stands alone as true unless the next word
/// is `true` or `false`.
fn read_value<'a>(
    flag: &str,
    kind: ParamKind,
    inline: Option<&'a str>,
    rest: &mut std::slice::Iter<'a, String>,
) -> Result<Value, UsageError> {
    if kind == ParamKind::Flag {
        let text = match inline {
            Some(text) => text,
            None => match rest.as_slice().first().map(String::as_str) {
                Some(word @ ("true" | "false")) => {
                    rest.next();
                    word
                }
                _ => "true",
            },
        };
        return text.parse::<bool>().map(Value::Bool).map_err(|_| usage(format!("`--{flag}` must be true or false")));
    }
    let text = inline.or_else(|| rest.next().map(String::as_str)).ok_or_else(|| usage(format!("`--{flag}` needs a value")))?;
    match kind {
        ParamKind::Items => {
            serde_json::from_str(text).map_err(|error| usage(format!("`--{flag}` is not JSON: {error}")))
        }
        _ => Ok(Value::String(text.to_string())),
    }
}

fn usage(message: String) -> UsageError {
    UsageError { message }
}
