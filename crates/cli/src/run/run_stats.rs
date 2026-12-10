use serde_json::Value;

use crate::args::{read_verb_args, UsageError, Verb};
use crate::savings::{read_savings_stats, stats_text};

/// Answers `ccxiu stats`: the recorded tokens-saved estimates since the window's start, as text or, with `json` or a
/// `--json` word among `words`, as one JSON line. `words` are the words after `stats`; the others are read as the
/// command's arguments, so an unknown word or a `--since` that cannot be read is a usage error. Needs no repository.
pub fn run_stats(
    words: &[String],
    json: bool,
    env: &dyn Fn(&str) -> Option<String>,
    now_secs: u64,
) -> Result<String, UsageError> {
    let json = json || words.iter().any(|word| word == "--json");
    let rest: Vec<String> = words.iter().filter(|word| *word != "--json").cloned().collect();
    let call = read_verb_args(Verb::Stats, &rest)?;
    let since = call.args.get("since").and_then(Value::as_str);
    let stats = read_savings_stats(env, now_secs, since).map_err(|message| UsageError { message })?;
    Ok(if json { format!("{stats}\n") } else { stats_text(&stats) })
}
