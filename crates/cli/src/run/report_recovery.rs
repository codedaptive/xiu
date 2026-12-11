use crate::answer::{Answer, Outcome, Recovered};
use edits::{tell_ting, TingClient};
use std::path::Path;

/// Reports the recovery that ran before the command on `answer`: lists each batch in `recovered` (planned under
/// `dry_run`). After a real recovery that put files back, Ting is told once of every restored path (relative, with
/// forward slashes, in record order, each once). When it is not, the reason carries why, and the step for catching
/// Ting up names the restored paths: on a written answer it is the next step and also names the paths the command
/// wrote; on any other answer it follows the command's own next step. Under `dry_run` Ting is not told.
pub fn report_recovery(
    answer: &mut Answer,
    records: &[files::Recovered],
    dry_run: bool,
    repo: &Path,
    ting: &dyn TingClient,
) {
    answer.recovered =
        records.iter().map(|record| Recovered { batch_id: record.batch_id.clone(), planned: dry_run }).collect();
    if dry_run {
        return;
    }
    let mut paths = Vec::new();
    for path in records.iter().flat_map(|record| &record.files) {
        let parts: Vec<_> = path.iter().map(|part| part.to_string_lossy()).collect();
        push_once(&mut paths, parts.join("/"));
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
        answer.next = format!("{}; {}", answer.next, catch_up(&paths));
        return;
    }
    for file in &answer.files {
        push_once(&mut paths, file.path.clone());
    }
    answer.next = catch_up(&paths);
}

fn catch_up(paths: &[String]) -> String {
    format!("run ccting changed {} once Code Chi Ting answers, or let its watcher catch up", paths.join(" "))
}

fn push_once(paths: &mut Vec<String>, path: String) {
    if !paths.contains(&path) {
        paths.push(path);
    }
}
