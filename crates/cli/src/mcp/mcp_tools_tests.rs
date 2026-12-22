// codechi:test zut
use super::mcp_tools;
use serde_json::json;

#[test]
fn mcp_tools_lists_every_command_with_its_schema() {
    let rows = [
        ("xiu_edit", &[("symbol", "string"), ("old_source", "string"), ("new_source", "string"), ("base_hash", "string")][..],
            &["symbol", "old_source", "new_source"][..]),
        ("xiu_edit_file", &[("path", "string"), ("old_string", "string"), ("new_string", "string"), ("replace_all", "boolean"),
            ("base_hash", "string")][..], &["path", "old_string", "new_string"][..]),
        ("xiu_write", &[("path", "string"), ("content", "string"), ("base_hash", "string")][..], &["path", "content"][..]),
        ("xiu_rename", &[("symbol", "string"), ("new_name", "string")][..], &["symbol", "new_name"][..]),
        ("xiu_move", &[("symbol", "string"), ("target_path", "string")][..], &["symbol", "target_path"][..]),
        ("xiu_inline", &[("symbol", "string"), ("delete", "boolean")][..], &["symbol"][..]),
        ("xiu_delete", &[("symbol", "string"), ("cascade", "string"), ("allow_test_callers", "boolean")][..], &["symbol"][..]),
        ("xiu_batch", &[("items", "array")][..], &["items"][..]),
        ("xiu_undo", &[("batch_id", "string")][..], &["batch_id"][..]),
        ("xiu_stats", &[("since", "string")][..], &[][..]),
    ];
    let tools = mcp_tools();
    let tools = tools.as_array().expect("an array");
    assert_eq!(tools.len(), rows.len());
    for (tool, (name, properties, required)) in tools.iter().zip(rows) {
        assert_eq!(tool["name"], name);
        assert!(tool["description"].as_str().is_some_and(|text| !text.is_empty()), "{name}");
        let schema = &tool["inputSchema"];
        assert_eq!(schema["type"], "object", "{name}");
        assert_eq!(schema["required"], json!(required), "{name}");
        let listed = schema["properties"].as_object().expect("properties");
        assert_eq!(listed.len(), properties.len() + 1, "{name}");
        assert_eq!(listed["dry_run"]["type"], "boolean", "{name}");
        for (property, kind) in properties {
            assert_eq!(listed[*property]["type"], *kind, "{name} {property}");
        }
    }
    assert_eq!(tools[6]["inputSchema"]["properties"]["cascade"]["enum"], json!(["off", "preview", "apply"]));
}
