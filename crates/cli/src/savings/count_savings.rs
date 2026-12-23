use std::collections::BTreeSet;
use std::path::Path;

use super::append_savings_log::append_savings_log;
use super::read_savings_config::read_savings_config;
use super::{
    credit_files, line_switched_on, plain_session, savings_log_line, savings_numbers, savings_paths, seen_files,
    utc_timestamp, Savings, SavingsConfig,
};
use crate::answer::{Answer, Outcome};
use crate::args::Verb;

pub fn count_savings(
    disk: &dyn files::Disk,
    answer: &Answer,
    output_chars: u64,
    repo: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now_secs: u64,
    warn: &mut dyn FnMut(String),
) -> (Savings, bool) {
    let session_value = env("CODETEAM_SESSION");
    let plain = plain_session(session_value.as_deref());
    let session = plain.unwrap_or_default();
    let candidates: Vec<String> = if answer.outcome == Outcome::Written && !answer.repeated && answer.verb != Verb::Undo {
        answer.files.iter().map(|file| repo.join(&file.path).to_string_lossy().into_owned()).collect()
    } else {
        Vec::new()
    };
    let paths = savings_paths(env);
    let config = paths.as_ref().map_or_else(SavingsConfig::default, |(config, _)| read_savings_config(disk, config, warn));
    let seen: BTreeSet<String> = paths
        .as_ref()
        .filter(|_| !session.is_empty())
        .map(|(_, log)| [log.with_extension("jsonl.1"), log.clone()])
        .into_iter()
        .flatten()
        .filter_map(|log| String::from_utf8(disk.read(&log).ok()?).ok())
        .flat_map(|text| seen_files(&text, session))
        .collect();
    let credited = credit_files(&candidates, &seen);
    let baseline_chars = credited
        .iter()
        .filter_map(|path| answer.files.iter().zip(&candidates).find(|(_, candidate)| *candidate == path))
        .map(|(file, _)| if file.old_hash.is_some() { file.old_chars } else { 0 })
        .sum();
    let savings = savings_numbers(baseline_chars, output_chars);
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
        append_savings_log(disk, log, &line);
    }
    let variable = env("CCXIU_TOKENS_SAVED");
    (savings, line_switched_on(variable.as_deref(), config.savings_line, plain))
}
