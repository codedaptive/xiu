// codechi:test zut
use super::{DryView, TingReachAnswers};
use ting::FakeTing;
use refactor::ReachAnswers;
use serde_json::json;
use std::path::Path;
use ting::Lookup;

#[test]
fn reachable_discounts_only_simulated_removals() {
    let root = Some("root");
    let other = Some("other");
    for (dry, callers, outside, expected, reached) in [
        (false, vec![root, other], false, vec!["root", "other"], true),
        (true, vec![root], false, vec![], false),
        (true, vec![root, other], false, vec!["other"], true),
        (true, vec![root, None], false, vec!["a file-level use"], true),
        (true, vec![root], true, vec![], false),
        (true, vec![], false, vec![], true),
    ] {
        let mut ting = FakeTing::default();
        let by: Vec<_> = callers.iter().map(|id| json!({
            "id":id,"file":"use.py","line":3,"kind":"reference"
        })).collect();
        let answer = serde_json::from_value(json!({
            "id":"mid", "reached":true, "from_outside":outside, "files":[],
            "completeness":{"complete":true}, "by":by
        })).unwrap();
        ting.reachable.insert("mid".into(), Ok(Lookup::Answered(answer)));
        let answers = TingReachAnswers {
            repo: Path::new("."), ting: &ting, members: Default::default(),
            places: Default::default(), seen: Default::default(),
            files: Default::default(), unverified: Default::default(), problem: Default::default(),
        };
        let view = DryView { answers: &answers, removed: dry.then(|| vec!["root".into()].into()) };
        let reach = view.reachable("mid");
        let ids: Vec<_> = reach.by.iter().map(|caller| caller.id.as_str()).collect();
        assert_eq!((ids, reach.reached, reach.from_outside), (expected, reached, outside), "{callers:?} dry={dry}");
    }
}
