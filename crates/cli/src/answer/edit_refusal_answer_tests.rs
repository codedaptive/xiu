// codechi:test zut
use super::{answer_json, answer_text, edit_refusal_answer, Outcome, RefusalKind};
use crate::args::Verb;
use crate::exit::{exit_code_for, ExitCode};
use edits::{Candidate, EditSymbolRefusal, RefusalCause};

#[test]
fn edit_refusal_answer_keeps_the_reason_and_ordered_candidates() {
    use edits::Outcome as EditOutcome;
    let rows = [
        (Some(RefusalCause::OldTextNotFound), false, EditOutcome::Refused, Outcome::Refused, Some(RefusalKind::OldTextNotFound), "refused", ExitCode::Refused),
        (Some(RefusalCause::StaleHash), false, EditOutcome::Stale, Outcome::Stale, Some(RefusalKind::StaleHash), "stale", ExitCode::Stale),
        (Some(RefusalCause::TingUnavailable), false, EditOutcome::Unavailable, Outcome::Unavailable, Some(RefusalKind::TingUnavailable), "unavailable", ExitCode::Unavailable),
        (Some(RefusalCause::NotIndexed), false, EditOutcome::Unavailable, Outcome::Unavailable, Some(RefusalKind::NotIndexed), "unavailable", ExitCode::Unavailable),
        (Some(RefusalCause::PathRefused), true, EditOutcome::Refused, Outcome::Refused, Some(RefusalKind::SymbolAmbiguous), "refused", ExitCode::Refused),
        (None, false, EditOutcome::Refused, Outcome::Refused, Some(RefusalKind::PathMissing), "refused", ExitCode::Refused),
        (Some(RefusalCause::PathRefused), false, EditOutcome::Written, Outcome::Written, None, "written", ExitCode::Done),
    ];
    for (index, (cause, with_candidates, edit_outcome, outcome, kind, word, exit)) in rows.into_iter().enumerate() {
        let candidates = if with_candidates {
            vec![
                Candidate { id: "b.rs::f".into(), file: "b.rs".into(), start_line: 8 },
                Candidate { id: "a.rs::f".into(), file: "a.rs".into(), start_line: 2 },
            ]
        } else {
            vec![]
        };
        let reason = if cause.is_none() { "src/a.rs does not exist" } else { "arbitrary explanation" };
        let refusal = match cause {
            Some(cause) => EditSymbolRefusal::caused(cause, edit_outcome, reason, candidates.clone()),
            None => EditSymbolRefusal::Disk(files::FilesError::Missing { path: "src/a.rs".into() }),
        };
        let answer = edit_refusal_answer(Verb::Edit, refusal);
        assert_eq!(answer.kind, kind, "row {index}");
        assert_eq!(answer.outcome, outcome, "row {index}");
        assert_eq!(answer.reason.as_deref(), Some(reason), "row {index}");
        assert_eq!(answer.candidates, candidates, "row {index}");
        assert_eq!(exit_code_for(answer.outcome), exit, "row {index}");
        let text = answer_text(&answer, None);
        assert!(text.lines().any(|line| line == format!("edit: {word}")), "row {index}: {text}");
        assert!(text.lines().any(|line| line == format!("reason: {reason}")), "row {index}: {text}");
        let json = answer_json(&answer);
        assert_eq!(json["outcome"], word, "row {index}");
        assert_eq!(json["reason"], reason, "row {index}");
    }
}
