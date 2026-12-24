use super::{member_columns, TingReachAnswers};
use crate::answer::{file_answer, files_error_answer, Answer, Outcome};
use crate::args::{Verb, VerbCall};
use crate::batch_verbs::WriteScope;
use crate::symbol_verbs::{source_language, symbol_canonical, write_symbol_batch};
use std::collections::HashMap;
use std::path::Path;
use ting::FileHash;

pub(super) fn remove_member(
    answers: &TingReachAnswers<'_>,
    id: &str,
    call: &VerbCall,
    planned: Option<&mut HashMap<String, Vec<u8>>>,
    scope: WriteScope<'_>,
    ting: &dyn ting::Ting,
) -> Result<Answer, Box<Answer>> {
    let verb = Verb::Delete;
    let mut members = answers.members.borrow_mut();
    let Some(member) = members.iter().find(|member| member.id == id).cloned() else {
        let reason = format!("unknown cascade member: {id}");
        return Err(Box::new(file_answer(verb, Outcome::Refused, vec![], Some(reason))));
    };
    let path = &member.file;
    let stale = || Box::new(file_answer(verb, Outcome::Stale, vec![], Some(format!("{path}: stale hash"))));
    let current = files::read_within(scope.disk, answers.repo, scope.walls, Path::new(path))
        .map_err(|error| Box::new(files_error_answer(verb, error)))?.ok_or_else(stale)?;
    let disk_hash = current.hash;
    answers.seen.borrow_mut().entry(disk_hash.clone()).or_insert_with(|| current.bytes.clone());
    if answers.files.borrow().iter().any(|f| f.file == *path && (f.stale || f.hash.as_ref() != Some(&disk_hash))) {
        return Err(stale());
    }
    let prior = planned.as_ref().and_then(|files| files.get(path));
    let bytes = prior.unwrap_or(&current.bytes);
    let start = usize::try_from(member.start_line).map_err(|_| stale())?;
    let end = usize::try_from(member.end_line).map_err(|_| stale())?;
    let text = String::from_utf8_lossy(bytes);
    let language = source_language(path).map_or_else(|other| other, String::from);
    let (start_col, end_col) = member_columns(answers, &member)?;
    if !member_text_matches(answers, id, bytes, start, end).unwrap_or(false) {
        return Err(stale());
    }
    let cut = refactor::cut_symbol(bytes, start, end, start_col, end_col, &member.name, &language).map_err(|refusal| {
        Box::new(file_answer(verb, Outcome::Refused, vec![], Some(refusal.placed(path))))
    })?;
    let first = cut.symbol.start_line;
    let removed = cut.removed;
    let chars = edits::char_count(Some(text.as_bytes()));
    let changed = {
        let kept = String::from_utf8_lossy(&removed.content);
        let before = refactor::lossy_column(&removed.content, removed.offset);
        edits::line_span(&kept, before, before)
    };
    let first = u32::try_from(first).map_err(|_| stale())?;
    let virtual_change = planned.as_ref().map(|_| {
        let old_hash = prior.map_or_else(|| disk_hash.clone(), |content| files::hash_bytes(content));
        (old_hash, removed.content.clone())
    });
    let new_content = removed.content.clone();
    let write = (path.clone(), Some(disk_hash), chars, removed.content, changed, files::detect_eol(&text));
    let canonical = symbol_canonical(verb, &member.id, &call.args);
    let mut answer = write_symbol_batch(verb, &canonical, vec![write], planned.is_some(), scope, ting)?;
    answers.seen.borrow_mut().insert(files::hash_bytes(&new_content), new_content);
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
    refactor::shift_members(&mut members, &member, first);
    Ok(answer)
}

fn member_text_matches(
    answers: &TingReachAnswers<'_>, id: &str, bytes: &[u8], start: usize, end: usize,
) -> Option<bool> {
    let places = answers.places.borrow();
    let place = places.get(id)?;
    let seen = answers.seen.borrow();
    let original = seen.get(&place.hash)?;
    let first = usize::try_from(place.start_line).ok()?;
    let last = usize::try_from(place.end_line).ok()?;
    let mut expected = raw_lines(original).skip(first.checked_sub(1)?);
    let mut shifted = raw_lines(bytes).skip(start.checked_sub(1)?);
    let mut matches = true;
    for _ in start..=end {
        let Some(line) = shifted.next() else {
            return Some(matches);
        };
        matches &= expected.next() == Some(line);
    }
    Some(matches && end.checked_sub(start) == last.checked_sub(first))
}

fn raw_lines(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes.split_inclusive(|&byte| byte == b'\n').map(|line| line.strip_suffix(b"\n").unwrap_or(line))
}
