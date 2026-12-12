use super::TingReachAnswers;
use crate::answer::Outcome;
use crate::symbol_verbs::FakeTing;
use refactor::{decide_delete, CallerKind, Decision, ReachAnswers};
use serde_json::json;
use std::path::Path;
use ting::Lookup;

fn adapter(ting: &FakeTing) -> TingReachAnswers<'_> {
    TingReachAnswers {
        repo: Path::new("."), ting, members: Default::default(), files: Default::default(), problem: Default::default(),
    }
}

#[test]
fn reachable_preserves_test_exceptions_but_not_for_file_level_uses() {
    for (id, kind, expected, allowed) in [
        (Some("caller"), "call", CallerKind::Call, false),
        (Some("caller"), "reference", CallerKind::Reference, false),
        (Some("test"), "test", CallerKind::Test, true),
        (None, "reference", CallerKind::Reference, false),
        (None, "test", CallerKind::Reference, false),
    ] {
        let mut ting = FakeTing::default();
        let answer = serde_json::from_value(json!({
            "id":"root", "reached":true, "from_outside":false, "files":[], "completeness":{"complete":true},
            "by":[{"id":id,"file":"use.py","line":3,"kind":kind}]
        })).unwrap();
        ting.reachable.insert("root".into(), Ok(Lookup::Answered(answer)));
        let reach = adapter(&ting).reachable("root");
        assert_eq!(reach.by[0].kind, expected, "{id:?} {kind}");
        assert_eq!(decide_delete(&reach, true) == Decision::Allowed, allowed, "{id:?} {kind}");
        assert_eq!(reach.by[0].id, id.unwrap_or("a file-level use"));
    }
}

#[test]
fn orphaned_by_keeps_first_places_and_stops_on_incomplete_rounds() {
    for complete in [true, false] {
        let mut ting = FakeTing::default();
        let answer = serde_json::from_value(json!({
            "ids":["root"],"files":[{"file":"a.py","hash":"abc","stale":false}],
            "orphaned":[
                {"id":"a","file":"a.py","name":"a","kind":"function","start_line":2,"end_line":4},
                {"id":"a","file":"b.py","name":"a","kind":"function","start_line":9,"end_line":10}
            ],"completeness":{"complete":complete}
        })).unwrap();
        ting.orphaned_by.insert(vec!["root".into()], Ok(Lookup::Answered(answer)));
        let answers = adapter(&ting);
        let added = answers.orphaned_by(&["root".into()]);
        if complete {
            assert_eq!(added, ["a"]);
            assert_eq!(answers.members.borrow()[0].start_line, 2);
            assert_eq!(answers.files.borrow()[0].hash.as_deref(), Some("abc"));
        } else {
            assert!(added.is_empty());
            assert_eq!(answers.problem.get().unwrap().outcome, Outcome::Refused);
        }
    }
}
