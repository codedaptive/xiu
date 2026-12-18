use crate::answer::{file_answer, files_error_answer, ting_catch_up, Answer, FileChange, Outcome};
use crate::args::Verb;
use crate::batch_verbs::file_change_from_record;
use edits::{tell_ting, LinesChanged, TingClient};
use files::{BatchItem, Eol};
use std::path::Path;

type Write = (String, Option<String>, u64, Vec<u8>, LinesChanged, Eol);

pub fn write_symbol_batch(
    verb: Verb,
    canonical: &[u8],
    writes: Vec<Write>,
    dry_run: bool,
    repo: &Path,
    walls: Option<&str>,
    ting: &dyn TingClient,
) -> Result<Answer, Box<Answer>> {
    let mut changes = Vec::new();
    let mut items = Vec::new();
    let mut notes = Vec::new();
    for (path, hash, old_chars, bytes, lines_changed, eol) in writes {
        notes.extend(super::parse_note(verb, ting, repo, &path, &bytes)?);
        changes.push(FileChange {
            path: path.clone(), old_hash: hash.clone(), old_chars, lines_changed,
            new_hash: Some(files::hash_bytes(&bytes)), eol: Some(eol),
        });
        items.push(BatchItem::Write { path: path.into(), old_hash: hash, bytes });
    }
    let stop = |e| Box::new(files_error_answer(verb, e));
    let outcome = if dry_run {
        files::plan_batch_within(repo, walls, canonical, &items)
    } else {
        files::apply_batch_within(repo, walls, canonical, &items)
    }.map_err(stop)?;
    let kind = if dry_run { Outcome::Planned } else { Outcome::Written };
    let mut answer = file_answer(verb, kind, changes, None);
    answer.parse_checked = notes.is_empty();
    if outcome.already_done {
        let done = files::done_changes_within(repo, walls, &outcome.batch_id).map_err(stop)?.unwrap_or_default();
        answer.files = done.iter().map(file_change_from_record).collect();
        answer.batch_id = Some(outcome.batch_id);
        answer.repeated = !dry_run;
        answer.reason = Some("already written; nothing changed".into());
        return Ok(answer);
    }
    answer.batch_id = Some(outcome.batch_id);
    if !dry_run {
        let paths: Vec<_> = answer.files.iter().map(|f| f.path.as_str()).collect();
        if let Some(note) = tell_ting(ting, repo, &paths) {
            answer.ting_told = false;
            notes.push(note);
            answer.next = ting_catch_up(&paths.into_iter().map(String::from).collect::<Vec<_>>());
        }
    }
    answer.reason = (!notes.is_empty()).then(|| notes.join("; "));
    Ok(answer)
}
