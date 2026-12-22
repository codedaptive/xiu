// codechi:test zut
use serde_json::json;

use super::check_batch_items;

#[test]
fn check_batch_items_takes_well_formed_items_and_names_the_first_problem() {
    let rows = [
        // The four ops as the surface spec lists them.
        (
            json!([
                {"op": "edit", "symbol": "a.rs::f", "old_source": "fn f() {}", "new_source": "fn f() { g() }", "base_hash": "h1"},
                {"op": "edit_file", "path": "a.rs", "old_string": "x", "new_string": "y", "base_hash": "h2"},
                {"op": "move_file", "path": "a.rs", "destination": "b.rs", "expected_hash": "h3"},
                {"op": "delete_file", "path": "c.rs", "expected_hash": "h4"},
            ]),
            None,
        ),
        (json!([{"op": "edit_file", "path": "a.rs", "old_string": "x", "new_string": "y", "replace_all": true}]), None),
        (json!({"op": "delete_file", "path": "a.rs"}), Some("`items` must be an array of items")),
        (json!("[]"), Some("`items` must be an array of items")),
        (json!([]), Some("`items` must hold at least one item")),
        (json!([{"op": "delete_file", "path": "a.rs"}, 3]), Some("item 1: must be an object")),
        (json!([{"path": "a.rs"}]), Some("item 0: `op` must be one of edit, edit_file, move_file, delete_file")),
        (json!([{"op": "rename", "symbol": "f"}]), Some("item 0: `op` must be one of edit, edit_file, move_file, delete_file")),
        (json!([{"op": "edit", "symbol": "f", "old_source": "a"}]), Some("item 0: `edit` needs `new_source`")),
        (json!([{"op": "edit_file", "path": "a.rs", "new_string": "y"}]), Some("item 0: `edit_file` needs `old_string`")),
        // move_file and delete_file need only `path`; `destination` is optional.
        (json!([{"op": "move_file", "path": "a.rs"}]), None),
        (json!([{"op": "delete_file", "path": "a.rs", "destination": "b.rs"}]), None),
        (json!([{"op": "move_file", "destination": "b.rs"}]), Some("item 0: `move_file` needs `path`")),
        (json!([{"op": "move_file", "path": "a.rs", "destination": 2}]), Some("item 0: `destination` must be a string")),
        (json!([{"op": "delete_file"}]), Some("item 0: `delete_file` needs `path`")),
        (json!([{"op": "delete_file", "path": 7}]), Some("item 0: `path` must be a string")),
        (json!([{"op": "move_file", "path": "a", "destination": "b", "expected_hash": 1}]), Some("item 0: `expected_hash` must be a string")),
        (
            json!([{"op": "edit_file", "path": "a", "old_string": "x", "new_string": "y", "base_hash": null}]),
            Some("item 0: `base_hash` must be a string"),
        ),
        (
            json!([{"op": "edit_file", "path": "a", "old_string": "x", "new_string": "y", "replace_all": "yes"}]),
            Some("item 0: `replace_all` must be true or false"),
        ),
    ];
    for (items, expected) in rows {
        let got = check_batch_items(&items).err().map(|error| error.message);
        assert_eq!(got.as_deref(), expected, "{items}");
    }
}
