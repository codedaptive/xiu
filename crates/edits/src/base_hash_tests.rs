// codechi:test zut
use crate::BaseHash;
use serde_json::json;

#[test]
fn base_hash_round_trips_as_plain_string() {
    let rows = [
        (BaseHash::Absent, json!("absent")),
        (BaseHash::Hash("9f2c".to_string()), json!("9f2c")),
    ];
    for (base_hash, text) in rows {
        assert_eq!(serde_json::to_value(&base_hash).unwrap(), text, "{base_hash:?}");
        assert_eq!(serde_json::from_value::<BaseHash>(text).unwrap(), base_hash);
    }
}
