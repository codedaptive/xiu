use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::append_savings_log::append_savings_log;
use super::read_savings_config::read_savings_config;
use super::{
    credit_files, plain_session, savings_log_line, savings_numbers, savings_paths, seen_files, utc_timestamp, Savings,
    SavingsConfig,
};
use crate::answer::{Answer, Outcome};

/// Counts the tokens an answer saved against reading the files it changed, and logs the count.
///
/// Returns the numbers and whether the line is switched on, or None when nothing is counted: no plain
/// `CODETEAM_SESSION`, an answer that wrote nothing (a dry run is never counted), `state = false` in the config, or
/// no changed file that is new to this session. Each changed file is credited once per session, keyed by its
/// absolute path, as found in the lines of `savings.jsonl.1` and `savings.jsonl`. The baseline is each credited
/// file's size before the write (its `old_chars`); no changed file is read. A file the call created (no `old_hash`)
/// counts 0 but is still credited. A config file that is there but cannot be read or parsed is reported through
/// `warn` and leaves both switches on. The log is never written through a link found at its path beforehand (see
/// `append_savings_log` for the open), is rolled over to one older file at 16 MiB, and a failure to write it is
/// silent.
pub fn count_savings(
    answer: &Answer,
    output_chars: u64,
    repo: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now_secs: u64,
    warn: &mut dyn FnMut(String),
) -> Option<(Savings, bool)> {
    let session_value = env("CODETEAM_SESSION");
    let session = plain_session(session_value.as_deref())?;
    if answer.outcome != Outcome::Written {
        return None;
    }
    let candidates: Vec<String> =
        answer.files.iter().map(|file| repo.join(&file.path).to_string_lossy().into_owned()).collect();
    if candidates.is_empty() {
        return None;
    }
    let paths = savings_paths(env);
    let config = paths.as_ref().map_or_else(SavingsConfig::default, |(config, _)| read_savings_config(config, warn));
    if !config.state {
        return None;
    }
    let seen: BTreeSet<String> = paths
        .as_ref()
        .map(|(_, log)| [log.with_extension("jsonl.1"), log.clone()])
        .into_iter()
        .flatten()
        .filter_map(|log| fs::read_to_string(log).ok())
        .flat_map(|text| seen_files(&text, session))
        .collect();
    let credited = credit_files(&candidates, &seen);
    if credited.is_empty() {
        return None;
    }
    let baseline_chars = credited
        .iter()
        .filter_map(|path| answer.files.iter().zip(&candidates).find(|(_, candidate)| *candidate == path))
        .map(|(file, _)| if file.old_hash.is_some() { file.old_chars } else { 0 })
        .sum();
    let savings = savings_numbers(credited.len(), baseline_chars, output_chars);
    if let Some((_, log)) = &paths {
        let line = savings_log_line(
            &utc_timestamp(now_secs),
            &repo.to_string_lossy(),
            answer.verb.cli_name(),
            savings.output_tokens,
            savings.baseline_tokens,
            session,
            &credited,
        );
        append_savings_log(log, &line);
    }
    Some((savings, config.savings_line))
}
