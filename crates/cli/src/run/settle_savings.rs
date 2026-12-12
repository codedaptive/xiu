use std::path::Path;

use crate::answer::{answer_json, answer_text, Answer};
use crate::savings::{count_savings, savings_line};

/// Counts the tokens the answer saved, recording the call in the savings log, and sets its `tokens_saved` on every
/// call: 0 for an answer that wrote nothing.
///
/// The answer's own size is measured as it is printed without the count: the compact JSON object with its
/// `tokens_saved` key left out, or the text without the tokens-saved line. Returns the tokens-saved line to print
/// for a text answer when the line is switched on, a 0 count included (see `count_savings`).
pub fn settle_savings(
    answer: &mut Answer,
    json: bool,
    repo: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now_secs: u64,
    warn: &mut dyn FnMut(String),
) -> Option<String> {
    let printed = if json {
        let mut object = answer_json(answer);
        if let Some(fields) = object.as_object_mut() {
            fields.remove("tokens_saved");
        }
        object.to_string()
    } else {
        answer_text(answer, None)
    };
    let output_chars = u64::try_from(printed.chars().count()).unwrap_or(u64::MAX);
    let (savings, switched_on) = count_savings(answer, output_chars, repo, env, now_secs, warn);
    answer.tokens_saved = savings.saved;
    (switched_on && !json).then(|| savings_line(&savings))
}
