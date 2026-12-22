use super::{shift_members, TingReachAnswers};
use crate::answer::{file_answer, files_error_answer, Answer, Outcome};
use crate::args::{Verb, VerbCall};
use crate::batch_verbs::WriteScope;
use crate::symbol_verbs::{lines_refusal, source_language, symbol_canonical, write_symbol_batch};
use edits::{LinesChanged, TingClient};
use std::collections::HashMap;
use std::path::Path;
use ting::FileHash;

pub(super) fn remove_member(
    answers: &TingReachAnswers<'_>,
    id: &str,
    call: &VerbCall,
    planned: Option<&mut HashMap<String, Vec<u8>>>,
    scope: WriteScope<'_>,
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
    let disk = files::read_current_at(answers.repo, Path::new(path))
        .map_err(|error| Box::new(files_error_answer(verb, error)))?.ok_or_else(stale)?;
    let disk_hash = files::hash_bytes(&disk);
    if answers.files.borrow().iter().any(|f| f.file == *path && (f.stale || f.hash.as_ref() != Some(&disk_hash))) {
        return Err(stale());
    }
    let bytes = planned.as_ref().and_then(|files| files.get(path)).unwrap_or(&disk);
    let start = usize::try_from(member.start_line).map_err(|_| stale())?;
    let end = usize::try_from(member.end_line).map_err(|_| stale())?;
    let text = String::from_utf8_lossy(bytes);
    let language = source_language(path).map_or_else(|other| other, String::from);
    let first = refactor::symbol_lines(&text, start, end, &language).map_err(|why| {
        Box::new(file_answer(verb, Outcome::Refused, vec![], Some(lines_refusal(path, &why))))
    })?.start_line;
    let removed = refactor::remove_symbol_lines(bytes, first, end, &member.name).map_err(|error| {
        Box::new(file_answer(verb, Outcome::Refused, vec![], Some(format!("{path}: {error}"))))
    })?;
    let chars = text.chars().count().try_into().unwrap_or(u64::MAX);
    let line = first.min(removed.content.split_inclusive(|b| *b == b'\n').count());
    let changed = LinesChanged((line > 0).then_some((line, line)));
    let first = u32::try_from(first).map_err(|_| stale())?;
    let virtual_change = planned.as_ref().map(|_| (files::hash_bytes(bytes), removed.content.clone()));
    let write = (path.clone(), Some(disk_hash), chars, removed.content, changed, files::detect_eol(&text));
    let canonical = symbol_canonical(verb, &member.id, &call.args);
    let mut answer = write_symbol_batch(verb, &canonical, vec![write], planned.is_some(), scope, ting)?;
    if let Some((files, (old_hash, content))) = planned.zip(virtual_change) {
        if let Some(file) = answer.files.first_mut() {
            file.old_hash = Some(old_hash);
        }
        files.insert(path.clone(), content);
    } else {
        let mut hashes = answers.files.borrow_mut();
        hashes.retain(|f| f.file != *path);
        let hash = answer.files.first().and_then(|file| file.new_hash.clone());
        hashes.push(FileHash { file: path.clone(), hash, stale: false });
    }
    shift_members(&mut members, &member, first);
    Ok(answer)
}
