// codechi:test zit
use super::request_json;
use crate::{Verb, VerbCall};
use serde_json::json;

#[test]
fn request_json_is_the_args_with_dry_run_put_back() {
    let rows = [
        (Verb::EditFile, json!({"path": "a.rs", "old_string": "x", "new_string": "y"}), true,
         json!({"path": "a.rs", "old_string": "x", "new_string": "y", "dry_run": true})),
        (Verb::Write, json!({"path": "a.rs", "content": "", "base_hash": "absent"}), false,
         json!({"path": "a.rs", "content": "", "base_hash": "absent", "dry_run": false})),
    ];
    for (verb, args, dry_run, want) in rows {
        let serde_json::Value::Object(args) = args else { panic!("args is an object") };
        let call = VerbCall { verb, dry_run, args };
        assert_eq!(request_json(&call), want, "{verb:?}");
    }
}
