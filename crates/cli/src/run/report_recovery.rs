use crate::answer::{ting_catch_up, Answer, Kept, Outcome, Recovered};
use crate::file_verbs::slashed_path;
use edits::tell_ting;
use std::path::Path;

/// The step that ends the next step of every answer while a pending record is kept whole under the walls.
const RECOVER_KEPT: &str = "recover it from a session without walls";

pub fn report_recovery(
    answer: &mut Answer,
    report: &files::RecoveryReport,
    dry_run: bool,
    repo: &Path,
    ting: &dyn ting::Ting,
) {
    answer.recovered = report
        .recovered
        .iter()
        .map(|record| Recovered { batch_id: record.batch_id.clone(), planned: dry_run })
        .collect();
    answer.kept = report
        .kept
        .iter()
        .map(|record| Kept {
            batch_id: record.batch_id.clone(),
            paths: record.paths.iter().map(|path| slashed_path(path)).collect(),
        })
        .collect();
    if !dry_run {
        tell_restored(answer, &report.recovered, repo, ting);
    }
    if !answer.kept.is_empty() {
        answer.next = then(&answer.next, RECOVER_KEPT.to_string());
    }
}

fn tell_restored(answer: &mut Answer, records: &[files::Recovered], repo: &Path, ting: &dyn ting::Ting) {
    let mut paths = Vec::new();
    for path in records.iter().flat_map(|record| &record.files) {
        push_once(&mut paths, slashed_path(path));
    }
    let changed: Vec<&str> = paths.iter().map(String::as_str).collect();
    let Some(note) = tell_ting(ting, repo, &changed) else {
        return;
    };
    answer.reason = edits::join_notes(answer.reason.take().into_iter().chain([note]));
    answer.ting_told = false;
    if answer.outcome != Outcome::Written {
        answer.next = then(&answer.next, ting_catch_up(&paths));
        return;
    }
    for file in &answer.files {
        push_once(&mut paths, file.path.clone());
    }
    answer.next = ting_catch_up(&paths);
}

/// `first` followed by `step`, joined with `; `; an empty `first` is left out.
fn then(first: &str, step: String) -> String {
    if first.is_empty() {
        return step;
    }
    format!("{first}; {step}")
}

fn push_once(paths: &mut Vec<String>, path: String) {
    if !paths.contains(&path) {
        paths.push(path);
    }
}
