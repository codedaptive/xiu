use super::{remove_member, DeleteRequest, TingReachAnswers};
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::{Verb, VerbCall};
use crate::kept::check_edit_target;
use crate::symbol_verbs::{resolve_symbol_place, PartBTing};
use edits::TingClient;
use refactor::{delete_cascade, CascadeMode};
use std::path::Path;
use ting::{FileHash, Orphan};

pub fn run_delete(
    request: &DeleteRequest,
    call: &VerbCall,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    ting: &dyn TingClient,
    part_b: &dyn PartBTing,
) -> Answer {
    let verb = Verb::Delete;
    let place = match resolve_symbol_place(verb, ting, repo, &request.symbol) {
        Err(answer) => return *answer,
        Ok(found) => found.place,
    };
    let root = Orphan {
        id: place.id.clone(), name: place.name, kind: place.kind, file: place.file.clone(),
        start_line: place.start_line, end_line: place.end_line,
    };
    let file = FileHash { file: place.file, hash: Some(place.hash), stale: false };
    let answers = TingReachAnswers {
        repo, ting: part_b, members: vec![root].into(), files: vec![file].into(), problem: Default::default(),
    };
    let mode = match (request.cascade, request.dry_run) {
        (CascadeMode::Apply, true) => CascadeMode::Preview,
        (mode, _) => mode,
    };
    let mut answer = file_answer(verb, Outcome::Planned, vec![], None);
    let result = delete_cascade(&place.id, mode, request.allow_test_callers, &answers, |id| {
        if let Some(problem) = answers.problem.get() {
            return Err(problem.clone());
        }
        if answer.removed.is_empty() {
            for member in answers.members.borrow().iter() {
                check_edit_target(verb, repo, walls, kept, &member.file)?;
            }
        }
        let mut step = remove_member(&answers, answer.removed.len(), call, request.dry_run, walls, ting)?;
        step.removed = std::mem::take(&mut answer.removed);
        step.removed.push(id.to_owned());
        answer.files.append(&mut step.files);
        step.files = std::mem::take(&mut answer.files);
        step.reason = match (answer.reason.take(), step.reason) {
            (Some(previous), Some(note)) => Some(format!("{previous}; {note}")),
            (previous, note) => previous.or(note),
        };
        answer = step;
        Ok(())
    });
    let result = match answers.problem.into_inner() {
        Some(problem) => Err(problem),
        None => result,
    };
    if mode == CascadeMode::Apply {
        answer.chain = answers.members.into_inner().into_iter().map(|member| member.id).collect();
    }
    super::delete_answer(answer, result, request.dry_run)
}
