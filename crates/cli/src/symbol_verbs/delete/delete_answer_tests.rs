use super::delete_answer;
use crate::answer::{file_answer, Outcome};
use crate::args::Verb;
use refactor::CascadeOutcome;

#[test]
fn delete_answer_keeps_prior_changes_on_failure_but_not_plans() {
    let progress = file_answer(Verb::Delete, Outcome::Written, vec![], Some("root.py".into()));
    let stopped = CascadeOutcome::Stopped {
        removed: vec!["root".into()], at: "mid".into(), reason: "caller.py:7".into(),
    };
    let reason = delete_answer(progress, Ok(stopped), false).reason.unwrap();
    assert!(reason.starts_with("the cascade stopped at mid"));
    assert!(reason.contains("caller.py:7") && reason.ends_with("; root.py"));
    let stale = file_answer(Verb::Delete, Outcome::Stale, vec![], Some("leaf.py".into()));
    for (result, dry_run, outcome, removed) in [
        (Err(Box::new(stale)), false, Outcome::Stale, vec!["root"]),
        (Ok(CascadeOutcome::Removed { removed: vec!["root".into()] }), true, Outcome::Planned, vec![]),
    ] {
        let kind = if dry_run { Outcome::Planned } else { Outcome::Written };
        let mut progress = file_answer(Verb::Delete, kind, vec![], None);
        progress.removed.push("root".into());
        let answer = delete_answer(progress, result, dry_run);
        assert_eq!(answer.outcome, outcome, "dry_run={dry_run}");
        assert_eq!(answer.removed, removed, "dry_run={dry_run}");
    }
}
