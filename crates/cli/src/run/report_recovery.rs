use crate::answer::{Answer, Outcome, Recovered};
use crate::batch_verbs::notify_changed;
use edits::TingClient;
use std::path::Path;

/// Reports the recovery that ran before the command on `answer`: lists each batch in `recovered` (planned under
/// `dry_run`). After a real recovery that put files back, Ting is told once of every restored path (relative, with
/// forward slashes, in record order, each once). When it is not, the reason carries why and the next step names
/// the restored paths, then the paths the command wrote, for catching Ting up. Under `dry_run` Ting is not told.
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
    let Some(note) = notify_changed(ting, repo, &paths) else {
        return;
    };
    answer.reason = Some(match answer.reason.take() {
        Some(reason) => format!("{reason}; {note}"),
        None => note,
    });
    if answer.outcome == Outcome::Written {
        for file in &answer.files {
            push_once(&mut paths, file.path.clone());
        }
    }
    answer.next =
        format!("run ccting changed {} once Code Chi Ting answers, or let its watcher catch up", paths.join(" "));
}

fn push_once(paths: &mut Vec<String>, path: String) {
    if !paths.contains(&path) {
        paths.push(path);
    }
}
