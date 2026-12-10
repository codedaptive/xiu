use std::fs;
use std::io::Write;
use std::path::Path;

use super::{
    credit_files, plain_session, savings_log_line, savings_numbers, savings_paths, savings_switch, seen_files,
    utc_timestamp, Savings,
};
use crate::answer::{Answer, Outcome};

/// Counts the tokens an answer saved against reading the files it changed, and logs the count.
///
/// Returns the numbers and whether the line is switched on, or None when nothing is counted: no plain
/// `CODETEAM_SESSION`, an answer that changed nothing, or no changed file that is new to this session and can be
/// read. Each changed file is credited once per session, keyed by its absolute path. A config file that cannot be
/// read or parsed is reported through `warn` and leaves the line on. The log is never written through a link and a
/// failure to write it is silent.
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
    if !matches!(answer.outcome, Outcome::Written | Outcome::Planned) {
        return None;
    }
    let candidates: Vec<String> =
        answer.files.iter().map(|file| repo.join(&file.path).to_string_lossy().into_owned()).collect();
    if candidates.is_empty() {
        return None;
    }
    let paths = savings_paths(env);
    let switch = paths.as_ref().is_none_or(|(config, _)| read_switch(config, warn));
    let seen = paths
        .as_ref()
        .and_then(|(_, log)| fs::read_to_string(log).ok())
        .map(|text| seen_files(&text, session))
        .unwrap_or_default();
    let mut credited = Vec::new();
    let mut baseline_chars = 0u64;
    for file in credit_files(&candidates, &seen) {
        if let Ok(bytes) = fs::read(&file) {
            let chars = String::from_utf8_lossy(&bytes).chars().count();
            baseline_chars += u64::try_from(chars).unwrap_or(u64::MAX);
            credited.push(file);
        }
    }
    if credited.is_empty() {
        return None;
    }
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
        append_line(log, &line);
    }
    Some((savings, switch))
}

/// The config file's switch: true when the file is absent, and true with a warning when it cannot be read or parsed.
fn read_switch(config: &Path, warn: &mut dyn FnMut(String)) -> bool {
    if fs::symlink_metadata(config).is_err() {
        return true;
    }
    match fs::read_to_string(config).map_err(|error| error.to_string()).and_then(|text| savings_switch(&text)) {
        Ok(on) => on,
        Err(why) => {
            warn(format!("ccxiu: ignoring ~/.config/ccxiu/config.toml: {why}"));
            true
        }
    }
}

/// Appends one line to the log in one write, making its folder; silent on failure, and never through a link.
fn append_line(log: &Path, line: &str) {
    if fs::symlink_metadata(log).is_ok_and(|meta| is_link(&meta)) {
        return;
    }
    if let Some(folder) = log.parent() {
        if fs::create_dir_all(folder).is_err() {
            return;
        }
    }
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(log) {
        // A write that fails changes nothing the caller sees: the count stands and the log misses one line.
        let _ = file.write_all(format!("{line}\n").as_bytes());
    }
}

/// Whether the path is a link: a symlink, or on Windows any reparse point.
fn is_link(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT
        if meta.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    meta.file_type().is_symlink()
}
