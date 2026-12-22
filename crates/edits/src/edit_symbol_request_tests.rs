// codechi:test zut
use crate::EditSymbolRequest;
use serde_json::json;

#[test]
fn edit_symbol_request_reads_with_and_without_optional_fields() {
    let rows = [
        (json!({"symbol": "a::f", "old_source": "x", "new_source": "y"}), (None, false)),
        (
            json!({"symbol": "a::f", "old_source": "x", "new_source": "y", "base_hash": "ab12", "dry_run": true}),
            (Some("ab12".to_string()), true),
        ),
    ];
    for (input, (base_hash, dry_run)) in rows {
        let want = EditSymbolRequest {
            symbol: "a::f".to_string(),
            old_source: "x".to_string(),
            new_source: "y".to_string(),
            base_hash,
            dry_run,
        };
        assert_eq!(serde_json::from_value::<EditSymbolRequest>(input).unwrap(), want);
    }
    let absent = json!({"symbol": "a::f", "old_source": "x", "new_source": "y", "base_hash": "absent"});
    assert!(serde_json::from_value::<EditSymbolRequest>(absent).is_err(), "absent is only for write");
}
