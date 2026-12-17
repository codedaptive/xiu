// codechi:test zit
use crate::{plan_string_edit, LinesChanged, PlanRefusal, StringEditPlan};

#[test]
fn plan_string_edit_plans_or_refuses_per_contract() {
    let planned = |new_text: &str, first: usize, last: usize| -> Result<StringEditPlan, PlanRefusal> {
        Ok(StringEditPlan { new_text: new_text.to_string(), lines_changed: LinesChanged(Some((first, last))) })
    };
    let rows = [
        ("a\nb\nc\n", "b", "B", false, planned("a\nB\nc\n", 2, 2)),
        ("x\ny\nx\n", "x", "z", true, planned("z\ny\nz\n", 1, 3)),
        ("x\ny\nx\n", "x", "z", false, Err(PlanRefusal::Ambiguous { count: 2 })),
        ("abc", "q", "r", false, Err(PlanRefusal::NotFound)),
        ("abc", "", "r", false, Err(PlanRefusal::EmptyOldString)),
        ("a\nb\n", "b", "b1\nb2", false, planned("a\nb1\nb2\n", 2, 3)),
        ("a\nb\nc\n", "b\n", "", false, planned("a\nc\n", 2, 2)),
        ("a\nb\n", "a", "a\nX\n", false, planned("a\nX\n\nb\n", 1, 2)),
    ];
    for (text, old, new, replace_all, want) in rows {
        assert_eq!(plan_string_edit(text, old, new, replace_all), want, "{text:?} {old:?} {new:?} {replace_all}");
    }
}
