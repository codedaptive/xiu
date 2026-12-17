// codechi:test zit
use serde_json::{json, Value};

use super::{read_verb_args, Verb};

#[test]
fn read_verb_args_fills_positionals_and_named_arguments() {
    /// (verb, words, Ok((dry_run, args)) or Err(message))
    type Row = (Verb, &'static [&'static str], Result<(bool, Value), &'static str>);
    let rows: [Row; 22] = [
        (Verb::Stats, &["--since", "7d"], Ok((false, json!({"since": "7d"})))),
        (Verb::Rename, &["a.rs::f", "g", "--dry-run"], Ok((true, json!({"symbol": "a.rs::f", "new_name": "g"})))),
        (Verb::Rename, &["--dry-run", "a.rs::f", "g"], Ok((true, json!({"symbol": "a.rs::f", "new_name": "g"})))),
        (Verb::Move, &["f", "b.rs"], Ok((false, json!({"symbol": "f", "target_path": "b.rs"})))),
        (Verb::Undo, &["b-17"], Ok((false, json!({"batch_id": "b-17"})))),
        (
            Verb::Edit,
            &["f", "--old-source", "fn f() {}", "--new-source=fn f() { 1 }"],
            Ok((false, json!({"symbol": "f", "old_source": "fn f() {}", "new_source": "fn f() { 1 }"}))),
        ),
        (
            Verb::EditFile,
            &["a.rs", "--old-string", "--x", "--new-string", "y", "--replace-all"],
            Ok((false, json!({"path": "a.rs", "old_string": "--x", "new_string": "y", "replace_all": true}))),
        ),
        (Verb::Inline, &["f", "--delete", "false"], Ok((false, json!({"symbol": "f", "delete": false})))),
        (Verb::Inline, &["f", "--delete=true"], Ok((false, json!({"symbol": "f", "delete": true})))),
        (Verb::Delete, &["f", "--cascade", "apply"], Ok((false, json!({"symbol": "f", "cascade": "apply"})))),
        (
            Verb::Batch,
            &["--items", r#"[{"op":"delete_file","path":"a.rs"}]"#],
            Ok((false, json!({"items": [{"op": "delete_file", "path": "a.rs"}]}))),
        ),
        (Verb::Rename, &["--symbol", "a", "b"], Err("`rename` takes no argument `--symbol`")),
        (Verb::Rename, &["f", "--new-name=g"], Err("`rename` takes no argument `--new-name`")),
        (Verb::Rename, &["f", "g", "--to", "h"], Err("`rename` takes no argument `--to`")),
        (Verb::Rename, &["f", "g", "h"], Err("unexpected word `h`")),
        (Verb::Rename, &["f"], Err("`rename` needs the argument `new_name`")),
        (Verb::Delete, &["f", "--cascade", "off", "--cascade", "apply"], Err("`--cascade` is given twice")),
        (Verb::Edit, &["f", "--old-source"], Err("`--old-source` needs a value")),
        (Verb::Inline, &["f", "--delete=maybe"], Err("`--delete` must be true or false")),
        (Verb::Delete, &["f", "--cascade", "all"], Err("`cascade` must be one of off, preview, apply")),
        (Verb::Batch, &["--items", "[]"], Err("`items` must hold at least one item")),
        (Verb::Undo, &["--batch-id", "b-17"], Err("`undo` takes no argument `--batch-id`")),
    ];
    for (verb, words, expected) in rows {
        let words: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        let got = read_verb_args(verb, &words);
        match expected {
            Ok((dry_run, args)) => {
                let call = got.unwrap_or_else(|error| panic!("{verb:?} {words:?}: {}", error.message));
                assert_eq!((call.verb, call.dry_run, Value::Object(call.args)), (verb, dry_run, args), "{words:?}");
            }
            Err(message) => assert_eq!(got.map_err(|error| error.message), Err(message.to_string()), "{verb:?} {words:?}"),
        }
    }
    // The message starts with the flag and `is not JSON`; the rest is the JSON reader's own words.
    let not_json = read_verb_args(Verb::Batch, &["--items".to_string(), "[{".to_string()]).map_err(|error| error.message);
    assert!(not_json.as_ref().is_err_and(|message| message.starts_with("`--items` is not JSON: ")), "{not_json:?}");
}
