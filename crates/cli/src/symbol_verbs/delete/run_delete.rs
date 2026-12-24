use super::{remove_member, DeleteRequest, DryView, TingReachAnswers};
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::{Verb, VerbCall};
use crate::batch_verbs::WriteScope;
use crate::kept::check_edit_target;
use crate::symbol_verbs::resolve_symbol_place;
use refactor::{delete_cascade, CascadeMode};
use ting::{FileHash, Orphan};

pub fn run_delete(
    request: &DeleteRequest,
    call: &VerbCall,
    scope: WriteScope<'_>,
    kept: &[files::Kept],
    ting: &dyn ting::Ting,
) -> Answer {
    let WriteScope { disk, repo, walls, .. } = scope;
    let verb = Verb::Delete;
    let place = match resolve_symbol_place(verb, ting, repo, &request.symbol) {
        Err(answer) => return *answer,
        Ok(found) => found.place,
    };
    let places = std::collections::HashMap::from([(place.id.clone(), place.clone())]);
    let root = Orphan {
        id: place.id.clone(), name: place.name, kind: place.kind, file: place.file.clone(),
        start_line: place.start_line, end_line: place.end_line,
    };
    let file = FileHash { file: place.file, hash: Some(place.hash), stale: false };
    let answers = TingReachAnswers {
        repo, ting, members: vec![root].into(), files: vec![file].into(), problem: Default::default(),
        places: places.into(), seen: Default::default(), unverified: Default::default(),
    };
    let mode = request.cascade;
    let view = DryView { answers: &answers, removed: request.dry_run.then(Default::default) };
    let mut planned = request.dry_run.then(Default::default);
    let mut answer = file_answer(verb, Outcome::Planned, vec![], None);
    let mut pending = Vec::new();
    let result = delete_cascade(&place.id, mode, request.allow_test_callers, &view, |id| {
        if let Some(problem) = answers.problem.get() {
            return Err(problem.clone());
        }
        if answer.removed.is_empty() {
            for member in answers.members.borrow().iter() {
                check_edit_target(disk, verb, repo, walls, kept, &member.file)?;
            }
        }
        let step = remove_member(&answers, id, call, planned.as_mut(), scope, ting)?;
        if let Some(removed) = &view.removed {
            removed.borrow_mut().push(id.to_owned());
        }
        super::merge_member(&mut answer, step, &mut pending);
        answer.removed.push(id.to_owned());
        Ok(())
    });
    answer.unverified = answers.unverified.take();
    let result = match answers.problem.into_inner() {
        Some(problem) => Err(problem),
        None => result,
    };
    if mode == CascadeMode::Apply {
        answer.chain = answers.members.into_inner().into_iter().map(|member| member.id).collect();
    }
    let failed = result.is_err();
    let mut answer = super::delete_answer(answer, result);
    if failed && !pending.is_empty() {
        answer.ting_told = false;
        answer.next = format!("{}; {}", answer.next, crate::answer::ting_catch_up(&pending));
    }
    answer
}
