// codechi:test zut
use serde_json::{json, Map, Value};

use super::{check_verb_args, Verb};

fn map(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

#[test]
fn check_verb_args_takes_out_dry_run_and_checks_each_argument() {
    /// (verb, args, Ok((dry_run, args left)) or Err(message))
    type Row = (Verb, Value, Result<(bool, Value), &'static str>);
    let rows: [Row; 16] = [
        (Verb::Stats, json!({}), Ok((false, json!({})))),
        (Verb::Rename, json!({"symbol": "a.rs::f", "new_name": "g"}), Ok((false, json!({"symbol": "a.rs::f", "new_name": "g"})))),
        (
            Verb::Rename,
            json!({"symbol": "a.rs::f", "new_name": "g", "dry_run": true}),
            Ok((true, json!({"symbol": "a.rs::f", "new_name": "g"}))),
        ),
        (Verb::Inline, json!({"symbol": "f", "delete": false, "dry_run": false}), Ok((false, json!({"symbol": "f", "delete": false})))),
        (
            Verb::Delete,
            json!({"symbol": "f", "cascade": "preview", "allow_test_callers": true}),
            Ok((false, json!({"symbol": "f", "cascade": "preview", "allow_test_callers": true}))),
        ),
        (
            Verb::Batch,
            json!({"items": [{"op": "delete_file", "path": "a.rs"}]}),
            Ok((false, json!({"items": [{"op": "delete_file", "path": "a.rs"}]}))),
        ),
        (Verb::Rename, json!({"symbol": "f", "new_name": "g", "dry_run": "yes"}), Err("`dry_run` must be true or false")),
        (Verb::Rename, json!({"symbol": "f", "new_name": "g", "cascade": "off"}), Err("`rename` takes no argument `cascade`")),
        (Verb::EditFile, json!({"path": "a.rs", "old_string": "x", "newString": "y"}), Err("`edit-file` takes no argument `newString`")),
        (Verb::Rename, json!({"symbol": "f"}), Err("`rename` needs the argument `new_name`")),
        (Verb::Undo, json!({}), Err("`undo` needs the argument `batch_id`")),
        (Verb::Move, json!({"symbol": 3, "target_path": "b.rs"}), Err("`symbol` must be a string")),
        (Verb::Inline, json!({"symbol": "f", "delete": "true"}), Err("`delete` must be true or false")),
        (Verb::Delete, json!({"symbol": "f", "cascade": "all"}), Err("`cascade` must be one of off, preview, apply")),
        (Verb::Batch, json!({"items": "[]"}), Err("`items` must be an array of items")),
        (Verb::Batch, json!({"items": [{"op": "move_file"}]}), Err("item 0: `move_file` needs `path`")),
    ];
    for (verb, args, expected) in rows {
        let got = check_verb_args(verb, map(args.clone()));
        match expected {
            Ok((dry_run, left)) => {
                let call = got.unwrap_or_else(|error| panic!("{verb:?} {args}: {}", error.message));
                assert_eq!((call.verb, call.dry_run, Value::Object(call.args)), (verb, dry_run, left), "{args}");
            }
            Err(message) => assert_eq!(got.map_err(|error| error.message), Err(message.to_string()), "{verb:?} {args}"),
        }
    }
}
