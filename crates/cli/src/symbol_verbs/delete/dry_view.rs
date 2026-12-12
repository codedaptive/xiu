use super::TingReachAnswers;
use refactor::{ReachAnswers, Reachability};
use std::cell::RefCell;

pub(super) struct DryView<'a, 'b> {
    pub answers: &'b TingReachAnswers<'a>,
    pub removed: Option<RefCell<Vec<String>>>,
}

impl ReachAnswers for DryView<'_, '_> {
    fn reachable(&self, id: &str) -> Reachability {
        let mut reach = self.answers.reachable(id);
        if let Some(removed) = &self.removed {
            let removed = removed.borrow();
            let had_callers = !reach.by.is_empty();
            reach.by.retain(|caller| !removed.contains(&caller.id));
            if had_callers && reach.by.is_empty() {
                reach.reached = false;
            }
        }
        reach
    }

    fn orphaned_by(&self, set: &[String]) -> Vec<String> {
        self.answers.orphaned_by(set)
    }
}
