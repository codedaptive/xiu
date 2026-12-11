use crate::answer::{ting_catch_up, Answer, Kept, Outcome, Recovered};
use edits::{tell_ting, TingClient};
use std::path::Path;

/// The step that ends the next step of every answer while a pending record is kept whole under the walls.
const RECOVER_KEPT: &str = "recover it from a session without walls";

/// Reports the recovery that ran before the command on `answer`: lists each batch in `report.recovered` (planned
/// under `dry_run`) and each record in `report.kept` (its paths relative, with forward slashes), under `dry_run`
/// too. After a real recovery that put files back, Ting is told once of every restored path (relative, with forward
/// slashes, in record order, each once). When it is not, the reason carries why, and the step for catching Ting up
/// names the restored paths: on a written answer it is the next step and also names the paths the command wrote; on
/// any other answer it follows the command's own next step. Under `dry_run` Ting is not told. When a record was
/// kept, the next step ends with `recover it from a session without walls`, after whatever step comes before it
/// (an empty one is left out).
pub fn report_recovery(
    answer: &mut Answer,
    report: &files::RecoveryReport,
    dry_run: bool,
    repo: &Path,
    ting: &dyn TingClient,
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
            paths: record.paths.iter().map(|path| slash_joined(path)).collect(),
        })
        .collect();
    if !dry_run {
        tell_restored(answer, &report.recovered, repo, ting);
    }
    if !answer.kept.is_empty() {
        answer.next = then(&answer.next, RECOVER_KEPT.to_string());
    }
}

fn tell_restored(answer: &mut Answer, records: &[files::Recovered], repo: &Path, ting: &dyn TingClient) {
    let mut paths = Vec::new();
    for path in records.iter().flat_map(|record| &record.files) {
        push_once(&mut paths, slash_joined(path));
    }
    let changed: Vec<&str> = paths.iter().map(String::as_str).collect();
    let Some(note) = tell_ting(ting, repo, &changed) else {
        return;
    };
    answer.reason = Some(match answer.reason.take() {
        Some(reason) => format!("{reason}; {note}"),
        None => note,
    });
    // Only a written answer's next step is about Ting; any other outcome keeps its own step, so it goes first.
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

fn slash_joined(path: &Path) -> String {
    path.iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/")
}

fn push_once(paths: &mut Vec<String>, path: String) {
    if !paths.contains(&path) {
        paths.push(path);
    }
}
