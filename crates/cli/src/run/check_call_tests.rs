// codechi:test rit
use super::{check_call, CheckedCall};
use crate::args::{Verb, VerbCall};
use crate::batch_verbs::BatchItemRequest;
use edits::{EditFileRequest, TingClient};
use serde_json::{json, Value};
use std::path::Path;
use ting::{ChangedAnswer, ParseCheckAnswer, Part, SymbolAnswer, TingError};

struct FakeTing {
    answers: &'static [Part],
}

impl TingClient for FakeTing {
    fn answers(&self, part: Part) -> bool {
        self.answers.contains(&part)
    }

    fn parse_check(&self, _repo: &Path, _path: &str, _content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        Err(TingError::NotAvailable)
    }

    fn changed(&self, _repo: &Path, _paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        Err(TingError::NotAvailable)
    }

    fn symbol(&self, _repo: &Path, _id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        Err(TingError::NotAvailable)
    }
}

fn call(verb: Verb, dry_run: bool, args: Value) -> VerbCall {
    let Value::Object(args) = args else { panic!("args must be an object") };
    VerbCall { verb, dry_run, args }
}

fn usage(message: &str) -> Result<CheckedCall, String> {
    Err(message.to_string())
}

#[test]
fn check_call_reads_every_command_or_names_the_usage_error() {
    let edit_file = json!({"path":"a.txt", "old_string":"old", "new_string":"new"});
    let edit_item = json!({"items":[{"op":"edit", "symbol":"lib.rs::f", "old_source":"a", "new_source":"b"}]});
    let batch_edit = BatchItemRequest::Edit(edits::EditSymbolRequest {
        symbol: "lib.rs::f".into(),
        old_source: "a".into(),
        new_source: "b".into(),
        base_hash: None,
        dry_run: false,
    });
    let rows = [
        (
            "edit-file read, dry_run carried",
            call(Verb::EditFile, true, edit_file.clone()),
            false,
            Ok(CheckedCall::EditFile(EditFileRequest {
                path: "a.txt".to_string(),
                old_string: "old".to_string(),
                new_string: "new".to_string(),
                replace_all: false,
                base_hash: None,
                dry_run: true,
            })),
        ),
        (
            "edit-file base_hash absent",
            call(Verb::EditFile, false, json!({"path":"a.txt", "old_string":"o", "new_string":"n", "base_hash":"absent"})),
            false,
            usage("base_hash absent is only for write; this command takes the file's hash"),
        ),
        ("write without content", call(Verb::Write, false, json!({"path":"a.txt"})), false, usage("missing field `content`")),
        ("batch items not an array", call(Verb::Batch, false, json!({"items":"a.txt"})), false, usage("`items` must be an array of items")),
        (
            "batch move_file without destination",
            call(Verb::Batch, false, json!({"items":[{"op":"move_file", "path":"one.txt"}]})),
            false,
            usage("item 0: `move_file` needs `destination`"),
        ),
        (
            "batch edit item, Ting answers",
            call(Verb::Batch, false, edit_item.clone()),
            true,
            Ok(CheckedCall::Batch(vec![batch_edit.clone()])),
        ),
        ("batch edit item, no Ting", call(Verb::Batch, false, edit_item), false, Ok(CheckedCall::Batch(vec![batch_edit]))),
        (
            "batch read",
            call(Verb::Batch, false, json!({"items":[{"op":"delete_file", "path":"a.txt"}]})),
            true,
            Ok(CheckedCall::Batch(vec![BatchItemRequest::DeleteFile { path: "a.txt".to_string(), expected_hash: None }])),
        ),
        ("undo", call(Verb::Undo, false, json!({"batch_id":"abc"})), true, Ok(CheckedCall::Undo)),
        ("edit, no Ting", call(Verb::Edit, false, json!({})), false, Ok(CheckedCall::Unavailable)),
        ("rename, no Ting", call(Verb::Rename, false, json!({})), false, Ok(CheckedCall::Unavailable)),
        ("move, no Ting", call(Verb::Move, false, json!({})), false, Ok(CheckedCall::Unavailable)),
        ("inline, no Ting", call(Verb::Inline, false, json!({})), false, Ok(CheckedCall::Unavailable)),
        ("delete, no Ting", call(Verb::Delete, false, json!({})), false, Ok(CheckedCall::Unavailable)),
        (
            "edit, Ting answers",
            call(Verb::Edit, true, json!({"symbol":"lib.rs::f", "old_source":"a", "new_source":"b"})),
            true,
            Ok(CheckedCall::Edit(edits::EditSymbolRequest {
                symbol: "lib.rs::f".into(),
                old_source: "a".into(),
                new_source: "b".into(),
                base_hash: None,
                dry_run: true,
            })),
        ),
        (
            "edit base_hash absent",
            call(Verb::Edit, false, json!({"symbol":"f", "old_source":"a", "new_source":"b", "base_hash":"absent"})),
            true,
            usage("base_hash absent is only for write; this command takes the file's hash"),
        ),
        (
            "rename, Ting answers", call(Verb::Rename, true, json!({"symbol":"f","new_name":"g"})), true,
            Ok(CheckedCall::Rename(crate::symbol_verbs::RenameRequest {
                symbol: "f".into(), new_name: "g".into(), dry_run: true,
            })),
        ),
        (
            "move, Ting answers",
            call(Verb::Move, true, json!({"symbol":"lib.rs::f", "target_path":"src/util.rs"})),
            true,
            Ok(CheckedCall::Move(crate::symbol_verbs::MoveRequest {
                symbol: "lib.rs::f".into(), target_path: "src/util.rs".into(), dry_run: true,
            })),
        ),
        (
            "inline, Ting answers", call(Verb::Inline, false, json!({"symbol":"f"})), true,
            Ok(CheckedCall::Inline(crate::symbol_verbs::InlineRequest {
                symbol: "f".into(), delete: false, dry_run: false,
            })),
        ),
        (
            "inline, delete and dry run", call(Verb::Inline, true, json!({"symbol":"f","delete":true})), true,
            Ok(CheckedCall::Inline(crate::symbol_verbs::InlineRequest {
                symbol: "f".into(), delete: true, dry_run: true,
            })),
        ),
        (
            "delete, Ting answers", call(Verb::Delete, false, json!({"symbol":"f"})), true,
            Ok(CheckedCall::Delete(crate::symbol_verbs::DeleteRequest {
                symbol: "f".into(), cascade: refactor::CascadeMode::Off, allow_test_callers: false, dry_run: false,
            })),
        ),
        (
            "delete, dry run with test callers",
            call(Verb::Delete, true, json!({"symbol":"f","cascade":"apply","allow_test_callers":true})), true,
            Ok(CheckedCall::Delete(crate::symbol_verbs::DeleteRequest {
                symbol: "f".into(), cascade: refactor::CascadeMode::Apply, allow_test_callers: true, dry_run: true,
            })),
        ),
        (
            "delete, preview", call(Verb::Delete, false, json!({"symbol":"f","cascade":"preview"})), true,
            Ok(CheckedCall::Delete(crate::symbol_verbs::DeleteRequest {
                symbol: "f".into(), cascade: refactor::CascadeMode::Preview, allow_test_callers: false, dry_run: false,
            })),
        ),
    ];
    for (row, call, answers, want) in rows {
        let answers: &[Part] = if answers { &[Part::A, Part::B, Part::C] } else { &[] };
        let got = check_call(&call, &FakeTing { answers }).map_err(|error| error.message);
        assert_eq!(got, want, "{row}");
    }
}

#[test]
fn move_requires_both_parts() {
    let request = call(Verb::Move, false, json!({"symbol":"f", "target_path":"util.rs"}));
    for answers in [&[Part::B], &[Part::C]] {
        assert_eq!(check_call(&request, &FakeTing { answers }), Ok(CheckedCall::Unavailable), "{answers:?}");
    }
}
