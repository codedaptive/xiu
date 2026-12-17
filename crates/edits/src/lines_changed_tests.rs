// codechi:test zut
use crate::LinesChanged;
use serde_json::json;

#[test]
fn lines_changed_serialises_as_pair_or_empty() {
    let rows = [
        (LinesChanged(Some((12, 19))), json!([12, 19])),
        (LinesChanged(None), json!([])),
    ];
    for (lines, want) in rows {
        assert_eq!(serde_json::to_value(lines).unwrap(), want, "{lines:?}");
    }
}
