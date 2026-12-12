use super::delete_answer;
use crate::answer::{file_answer, Outcome};
use crate::args::Verb;
use refactor::CascadeOutcome;

#[test]
fn delete_answer_lists_planned_removals_and_keeps_progress_on_failure() {
    let progress = file_answer(Verb::Delete, Outcome::Written, vec![], Some("root.py".into()));
    let stopped = CascadeOutcome::Stopped {
        removed: vec!["root".into()], at: "mid".into(), reason: "caller.py:7".into(),
    };
    let reason = delete_answer(progress, Ok(stopped)).reason.unwrap();
    assert!(reason.starts_with("the cascade stopped at mid"));
    assert!(reason.contains("caller.py:7") && reason.ends_with("; root.py"));
    let stale = file_answer(Verb::Delete, Outcome::Stale, vec![], Some("leaf.py".into()));
    for (result, kind, outcome, removed) in [
        (Err(Box::new(stale)), Outcome::Written, Outcome::Stale, vec!["root"]),
        (Ok(CascadeOutcome::Removed { removed: vec!["root".into(), "mid".into()] }),
            Outcome::Planned, Outcome::Planned, vec!["root", "mid"]),
    ] {
        let mut progress = file_answer(Verb::Delete, kind, vec![], None);
        progress.removed.push("root".into());
        let answer = delete_answer(progress, result);
        assert_eq!(answer.outcome, outcome, "{removed:?}");
        assert_eq!(answer.removed, removed, "{outcome:?}");
    }
}
