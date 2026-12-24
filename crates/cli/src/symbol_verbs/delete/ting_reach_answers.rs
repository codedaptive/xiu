use crate::answer::{file_answer, Answer, Outcome, Unverified};
use crate::args::Verb;
use crate::symbol_verbs::{incomplete_reason, lookup_refusal, name_only_alone, unverified_places};
use refactor::{Caller, CallerKind, ReachAnswers, Reachability};
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::path::Path;
use ting::{Completeness, FileHash, Lookup, Orphan, ReachKind, TingError};

pub(super) struct TingReachAnswers<'a> {
    pub repo: &'a Path,
    pub ting: &'a dyn ting::Ting,
    pub places: RefCell<HashMap<String, ting::SymbolPlace>>,
    pub seen: RefCell<HashMap<String, Vec<u8>>>,
    pub members: RefCell<Vec<Orphan>>,
    pub files: RefCell<Vec<FileHash>>,
    pub unverified: RefCell<Vec<Unverified>>,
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
        Ok(value) => {
            let status = completeness(&value);
            if name_only_alone(status) {
                return Some(value);
            }
            let Some(reason) = incomplete_reason(status) else { return Some(value) };
            Box::new(file_answer(Verb::Delete, Outcome::Refused, vec![], Some(reason)))
        }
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
        let mut by: Vec<_> = answer.by.into_iter().map(|caller| {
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
        let name_only = name_only_alone(&answer.completeness);
        if name_only {
            let refs = match lookup_refusal(Verb::Delete, id, self.ting.references(self.repo, id)) {
                Ok(refs) => refs,
                Err(failure) => {
                    let _ = self.problem.set(failure);
                    return Reachability { from_outside: true, ..Default::default() };
                }
            };
            let places = unverified_places(&refs);
            let Some(place) = places.first() else {
                let reason = incomplete_reason(&answer.completeness);
                let _ = self.problem.set(Box::new(file_answer(Verb::Delete, Outcome::Refused, vec![], reason)));
                return Reachability { from_outside: true, ..Default::default() };
            };
            by.push(Caller {
                id: "a name-only use".into(), file: place.file.clone(), line: place.line, kind: CallerKind::Reference,
            });
            self.unverified.borrow_mut().extend(places);
        }
        Reachability { reached: answer.reached || name_only, from_outside: answer.from_outside, by }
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
