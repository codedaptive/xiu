use serde_json::Value;

use crate::args::{read_verb_args, UsageError, Verb};
use crate::savings::{read_savings_stats, stats_text};

pub fn run_stats(
    disk: &dyn files::Disk,
    words: &[String],
    json: bool,
    env: &dyn Fn(&str) -> Option<String>,
    now_secs: u64,
) -> Result<String, UsageError> {
    let json = json || words.iter().any(|word| word == "--json");
    let rest: Vec<String> = words.iter().filter(|word| *word != "--json").cloned().collect();
    let call = read_verb_args(Verb::Stats, &rest)?;
    let since = call.args.get("since").and_then(Value::as_str);
    let stats = read_savings_stats(disk, env, now_secs, since).map_err(|message| UsageError { message })?;
    Ok(if json { format!("{stats}\n") } else { stats_text(&stats) })
}
