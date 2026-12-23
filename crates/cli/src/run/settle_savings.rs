use std::path::Path;

use crate::answer::{answer_json, answer_text, Answer};
use crate::savings::{count_savings, savings_line};

pub fn settle_savings(
    disk: &dyn files::Disk,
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
    let output_chars = edits::char_count(Some(printed.as_bytes()));
    let (savings, switched_on) = count_savings(disk, answer, output_chars, repo, env, now_secs, warn);
    answer.tokens_saved = savings.saved;
    (switched_on && !json).then(|| savings_line(&savings))
}
