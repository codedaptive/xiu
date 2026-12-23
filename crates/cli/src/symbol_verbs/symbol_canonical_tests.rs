// codechi:test zut
use super::symbol_canonical;
use crate::Verb;
use serde_json::json;

#[test]
fn canonical_uses_resolved_id_and_sorted_arguments() {
    let args = json!({"symbol":"Get", "new_name":"Fetch"});
    assert_eq!(symbol_canonical(Verb::Rename, "id", args.as_object().unwrap()),
        br#"{"args":{"new_name":"Fetch","symbol":"Get"},"symbol":"id","verb":"rename"}"#);
}
