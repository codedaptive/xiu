use crate::args::{Param, ParamKind, Verb};
use serde_json::{json, Map, Value};

/// The MCP tool list: one `xiu_` tool for each command this build runs, its input schema built from the command's
/// params plus `dry_run`.
pub fn mcp_tools() -> Value {
    Verb::ALL.into_iter().filter(|verb| verb.is_built()).map(tool).collect()
}

fn tool(verb: Verb) -> Value {
    let mut properties: Map<String, Value> =
        verb.params().iter().map(|param| (param.name.to_string(), property(param))).collect();
    properties.insert(
        "dry_run".to_string(),
        json!({"type": "boolean", "description": "work the change out and answer as a real run would, writing nothing"}),
    );
    let required: Vec<&str> = verb.params().iter().filter(|param| param.required).map(|param| param.name).collect();
    json!({
        "name": verb.mcp_name(),
        "description": description(verb),
        "inputSchema": {"type": "object", "properties": properties, "required": required},
    })
}

fn property(param: &Param) -> Value {
    match param.kind {
        ParamKind::Text => json!({"type": "string", "description": param.about}),
        ParamKind::Flag => json!({"type": "boolean", "description": param.about}),
        ParamKind::Choice(allowed) => json!({"type": "string", "description": param.about, "enum": allowed}),
        ParamKind::Items => json!({"type": "array", "description": param.about}),
    }
}

fn description(verb: Verb) -> &'static str {
    match verb {
        Verb::Edit => "Replace one function or type's source, found by name; the old source must match what is there.",
        Verb::EditFile => "Replace text in one file; the old text must match exactly once unless replace_all is set.",
        Verb::Write => "Write a file's whole text.",
        Verb::Rename => "Rename a symbol and every reference to it, across files.",
        Verb::Move => "Move a symbol to another file and fix every import of it.",
        Verb::Inline => "Inline a symbol at every use, and delete it when asked.",
        Verb::Delete => "Delete a symbol, and with cascade the code only it uses.",
        Verb::Batch => "Write several changes as one, whole or not at all.",
        Verb::Undo => "Undo a written batch by its id.",
        Verb::Stats => "Sum the recorded tokens-saved estimates per repository over a period (default 7 days).",
    }
}
