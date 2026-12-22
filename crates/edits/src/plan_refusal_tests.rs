// codechi:test zut
use crate::PlanRefusal;

#[test]
fn plan_refusal_displays_its_cause() {
    let rows: [(PlanRefusal, &[&str]); 3] = [
        (PlanRefusal::EmptyOldString, &["empty"]),
        (PlanRefusal::NotFound, &["not found"]),
        (PlanRefusal::Ambiguous { count: 3 }, &["3", "replace_all"]),
    ];
    for (refusal, tokens) in rows {
        let text = refusal.to_string();
        for token in tokens {
            assert!(text.contains(token), "{text:?} lacks {token:?}");
        }
    }
}
