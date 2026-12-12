use super::TingReachAnswers;
use crate::answer::{file_answer, files_error_answer, Answer, Outcome};
use crate::args::{Verb, VerbCall};
use crate::symbol_verbs::{symbol_canonical, write_symbol_batch};
use edits::{LinesChanged, TingClient};
use std::path::Path;
use ting::FileHash;

pub(super) fn remove_member(
    answers: &TingReachAnswers<'_>,
    id: &str,
    call: &VerbCall,
    dry_run: bool,
    walls: Option<&str>,
    ting: &dyn TingClient,
) -> Result<Answer, Box<Answer>> {
    let verb = Verb::Delete;
    let mut members = answers.members.borrow_mut();
    let Some(member) = members.iter().find(|member| member.id == id).cloned() else {
        let reason = format!("unknown cascade member: {id}");
        return Err(Box::new(file_answer(verb, Outcome::Refused, vec![], Some(reason))));
    };
    let path = &member.file;
    let stale = || Box::new(file_answer(verb, Outcome::Stale, vec![], Some(format!("{path}: stale hash"))));
    let bytes = files::read_current_at(answers.repo, Path::new(path))
        .map_err(|error| Box::new(files_error_answer(verb, error)))?.ok_or_else(stale)?;
    let hash = files::hash_bytes(&bytes);
    let mut hashes = answers.files.borrow_mut();
    if hashes.iter().any(|f| f.file == *path && (f.stale || f.hash.as_ref() != Some(&hash))) {
        return Err(stale());
    }
    let start = usize::try_from(member.start_line).map_err(|_| stale())?;
    let end = usize::try_from(member.end_line).map_err(|_| stale())?;
    let removed = refactor::remove_symbol_lines(&bytes, start, end, &member.name).map_err(|error| {
        Box::new(file_answer(verb, Outcome::Refused, vec![], Some(format!("{path}: {error}"))))
    })?;
    let text = String::from_utf8_lossy(&bytes);
    let chars = text.chars().count().try_into().unwrap_or(u64::MAX);
    let line = start.min(removed.content.split_inclusive(|b| *b == b'\n').count());
    let changed = LinesChanged((line > 0).then_some((line, line)));
    let write = (path.clone(), Some(hash), chars, removed.content, changed, files::detect_eol(&text));
    let canonical = symbol_canonical(verb, &member.id, &call.args);
    let answer = write_symbol_batch(verb, &canonical, vec![write], dry_run, answers.repo, walls, ting)?;
    hashes.retain(|f| f.file != *path);
    let hash = answer.files.first().and_then(|file| file.new_hash.clone());
    hashes.push(FileHash { file: path.clone(), hash, stale: false });
    for next in members.iter_mut().filter(|next| next.file == *path && next.id != id) {
        if next.start_line > member.end_line {
            let count = member.end_line - member.start_line + 1;
            next.start_line -= count;
            next.end_line = next.end_line.saturating_sub(count);
        } else if next.end_line >= member.start_line {
            next.start_line = 0;
        }
    }
    Ok(answer)
}
