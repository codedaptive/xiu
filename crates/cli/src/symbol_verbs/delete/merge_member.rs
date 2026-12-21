use crate::answer::{ting_catch_up, Answer};

pub(super) fn merge_member(answer: &mut Answer, step: Answer, pending: &mut Vec<String>) {
    let paths: Vec<_> = step.files.iter().map(|file| file.path.clone()).collect();
    if step.next == ting_catch_up(&paths) {
        pending.extend(paths);
    }
    answer.ting_told &= step.ting_told && pending.is_empty();
    answer.parse_checked &= step.parse_checked;
    answer.next = if pending.is_empty() { step.next } else { ting_catch_up(pending) };
    answer.files.extend(step.files);
    answer.reason = match (answer.reason.take(), step.reason) {
        (Some(previous), Some(note)) => Some(format!("{previous}; {note}")),
        (previous, note) => previous.or(note),
    };
    answer.outcome = step.outcome;
    answer.batch_id = step.batch_id;
    answer.repeated = step.repeated;
}
