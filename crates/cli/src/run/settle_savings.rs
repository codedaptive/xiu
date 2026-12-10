use std::path::Path;

use crate::answer::{answer_json, answer_text, Answer};
use crate::savings::{count_savings, savings_line};

/// Counts the tokens the answer saved and sets its `tokens_saved`, 0 when nothing is counted.
///
/// The answer's own size is measured as it would be printed without the tokens-saved line: the compact JSON object,
/// or the text. Returns the tokens-saved line to print only for a text answer that was counted with the line
/// switched on.
pub fn settle_savings(
    answer: &mut Answer,
    json: bool,
    repo: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now_secs: u64,
    warn: &mut dyn FnMut(String),
) -> Option<String> {
    let printed = if json { answer_json(answer).to_string() } else { answer_text(answer, None) };
    let output_chars = u64::try_from(printed.chars().count()).unwrap_or(u64::MAX);
    let counted = count_savings(answer, output_chars, repo, env, now_secs, warn);
    answer.tokens_saved = counted.map_or(0, |(savings, _)| savings.saved);
    let (savings, switched_on) = counted?;
    (switched_on && !json).then(|| savings_line(&savings))
}
