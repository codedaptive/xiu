use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use crate::symbol_verbs::{incomplete_reason, lookup_refusal, PartBTing};
use refactor::{Caller, CallerKind, ReachAnswers, Reachability};
use std::cell::{OnceCell, RefCell};
use std::path::Path;
use ting::{Completeness, FileHash, Lookup, Orphan, ReachKind, TingError};

pub(super) struct TingReachAnswers<'a> {
    pub repo: &'a Path,
    pub ting: &'a dyn PartBTing,
    pub members: RefCell<Vec<Orphan>>,
    pub files: RefCell<Vec<FileHash>>,
    pub problem: OnceCell<Box<Answer>>,
}

fn checked<T>(
    answers: &TingReachAnswers<'_>,
    asked: &str,
    lookup: Result<Lookup<T>, TingError>,
    completeness: impl FnOnce(&T) -> &Completeness,
) -> Option<T> {
    let failure = match lookup_refusal(Verb::Delete, asked, lookup) {
        Err(problem) => problem,
        Ok(value) => match incomplete_reason(completeness(&value)) {
            None => return Some(value),
            Some(reason) => Box::new(file_answer(Verb::Delete, Outcome::Refused, vec![], Some(reason))),
        },
    };
    let _ = answers.problem.set(failure);
    None
}

impl ReachAnswers for TingReachAnswers<'_> {
    fn reachable(&self, id: &str) -> Reachability {
        let lookup = self.ting.reachable(self.repo, id);
        let Some(answer) = checked(self, id, lookup, |a| &a.completeness) else {
            return Reachability { from_outside: true, ..Default::default() };
        };
        self.files.borrow_mut().extend(answer.files);
        let by = answer.by.into_iter().map(|caller| {
            let kind = match (&caller.id, caller.kind) {
                (None, _) | (_, ReachKind::Reference) => CallerKind::Reference,
                (_, ReachKind::Test) => CallerKind::Test,
                (_, ReachKind::Call) => CallerKind::Call,
            };
            Caller {
                id: caller.id.unwrap_or_else(|| "a file-level use".into()),
                file: caller.file,
                line: caller.line,
                kind,
            }
        }).collect();
        Reachability { reached: answer.reached, from_outside: answer.from_outside, by }
    }

    fn orphaned_by(&self, set: &[String]) -> Vec<String> {
        let ids: Vec<_> = set.iter().map(String::as_str).collect();
        let lookup = self.ting.orphaned_by(self.repo, &ids);
        let Some(answer) = checked(self, &ids.join(", "), lookup, |a| &a.completeness) else {
            return vec![];
        };
        self.files.borrow_mut().extend(answer.files);
        let mut members = self.members.borrow_mut();
        let mut added = Vec::new();
        for orphan in answer.orphaned {
            if !members.iter().any(|member| member.id == orphan.id) {
                added.push(orphan.id.clone());
                members.push(orphan);
            }
        }
        added
    }
}
