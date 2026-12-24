// codechi:test zut
use std::cell::Cell;
use std::collections::HashMap;

use crate::delete::{delete_cascade, Caller, CallerKind, CascadeMode, CascadeOutcome, ReachAnswers, Reachability};

pub(super) struct Answers {
    pub(super) b3: HashMap<usize, Vec<&'static str>>,
    pub(super) b2: HashMap<&'static str, Reachability>,
    pub(super) b3_asked: Cell<usize>,
}

impl ReachAnswers for Answers {
    fn orphaned_by(&self, set: &[String]) -> Vec<String> {
        self.b3_asked.set(self.b3_asked.get() + 1);
        self.b3.get(&set.len()).map(|ids| ids.iter().map(|id| id.to_string()).collect()).unwrap_or_default()
    }

    fn reachable(&self, id: &str) -> Reachability {
        self.b2.get(id).cloned().unwrap_or_default()
    }
}

fn reached_by(id: &str, kind: CallerKind) -> Reachability {
    let by = vec![Caller { id: id.to_string(), file: "src/main.rs".to_string(), line: 9, kind }];
    Reachability { reached: true, by, from_outside: false }
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|id| id.to_string()).collect()
}

fn without_reason(outcome: CascadeOutcome) -> (CascadeOutcome, String) {
    match outcome {
        CascadeOutcome::Refused { reason } => (CascadeOutcome::Refused { reason: String::new() }, reason),
        CascadeOutcome::Stopped { removed, at, reason } => {
            (CascadeOutcome::Stopped { removed, at, reason: String::new() }, reason)
        }
        other => (other, String::new()),
    }
}

const ROOT: &str = "src/a.rs::root";
const B: &str = "src/a.rs::b";
const C: &str = "src/a.rs::c";

#[test]
fn delete_cascade_rows() {
    let chain = || vec![(1, vec![B]), (2, vec![C])];
    type Row = (
        &'static str,
        CascadeMode,
        bool,
        Vec<(usize, Vec<&'static str>)>,
        Vec<(&'static str, Reachability)>,
        Option<&'static str>,
        Result<CascadeOutcome, ()>,
        &'static str,
        Vec<&'static str>,
        bool,
    );
    let rows: Vec<Row> = vec![
        (
            "refused root in apply",
            CascadeMode::Apply,
            true,
            chain(),
            vec![(ROOT, reached_by("app::run", CallerKind::Call))],
            None,
            Ok(CascadeOutcome::Refused { reason: String::new() }),
            "app::run",
            vec![],
            true,
        ),
        (
            "refused root in off",
            CascadeMode::Off,
            true,
            chain(),
            vec![(ROOT, reached_by("app::run", CallerKind::Call))],
            None,
            Ok(CascadeOutcome::Refused { reason: String::new() }),
            "app::run",
            vec![],
            false,
        ),
        (
            "refused root in preview",
            CascadeMode::Preview,
            true,
            chain(),
            vec![(ROOT, reached_by("app::run", CallerKind::Call))],
            None,
            Ok(CascadeOutcome::Refused { reason: String::new() }),
            "app::run",
            vec![],
            false,
        ),
        (
            "preview of a three-symbol chain",
            CascadeMode::Preview,
            false,
            chain(),
            vec![],
            None,
            Ok(CascadeOutcome::Previewed { chain: ids(&[ROOT, B, C]) }),
            "",
            vec![],
            true,
        ),
        (
            "apply stops at a still-reached member (A18)",
            CascadeMode::Apply,
            false,
            chain(),
            vec![(C, reached_by("app::keep", CallerKind::Call))],
            None,
            Ok(CascadeOutcome::Stopped { removed: ids(&[ROOT, B]), at: C.to_string(), reason: String::new() }),
            "app::keep",
            vec![ROOT, B],
            true,
        ),
        (
            "apply of an unreached chain removes it all",
            CascadeMode::Apply,
            false,
            chain(),
            vec![],
            None,
            Ok(CascadeOutcome::Removed { removed: ids(&[ROOT, B, C]) }),
            "",
            vec![ROOT, B, C],
            true,
        ),
        (
            "off removes the root only and asks no B3",
            CascadeMode::Off,
            false,
            chain(),
            vec![],
            None,
            Ok(CascadeOutcome::Removed { removed: ids(&[ROOT]) }),
            "",
            vec![ROOT],
            false,
        ),
        (
            "allow_test_callers lets a test-only member through in apply",
            CascadeMode::Apply,
            true,
            chain(),
            vec![(B, reached_by("tests::b_works", CallerKind::Test))],
            None,
            Ok(CascadeOutcome::Removed { removed: ids(&[ROOT, B, C]) }),
            "",
            vec![ROOT, B, C],
            true,
        ),
        (
            "remover error on b comes back",
            CascadeMode::Apply,
            false,
            chain(),
            vec![],
            Some(B),
            Err(()),
            "",
            vec![ROOT],
            true,
        ),
    ];
    for (row, mode, allow, b3, b2, fail_on, expected, token, expected_removed, b3_may_be_asked) in rows {
        let answers =
            Answers { b3: b3.into_iter().collect(), b2: b2.into_iter().collect(), b3_asked: Cell::new(0) };
        let mut recorded: Vec<String> = Vec::new();
        let result = delete_cascade(ROOT, mode, allow, &answers, |id| {
            if Some(id) == fail_on {
                return Err(());
            }
            recorded.push(id.to_string());
            Ok::<(), ()>(())
        });
        let (outcome, reason) = match result {
            Ok(outcome) => {
                let (outcome, reason) = without_reason(outcome);
                (Ok(outcome), reason)
            }
            Err(error) => (Err(error), String::new()),
        };
        assert_eq!(outcome, expected, "row: {row}");
        assert!(reason.contains(token), "row: {row}: reason {reason:?} lacks {token:?}");
        assert_eq!(recorded, expected_removed, "row: {row}");
        if !b3_may_be_asked {
            assert_eq!(answers.b3_asked.get(), 0, "row: {row}");
        }
    }
}
