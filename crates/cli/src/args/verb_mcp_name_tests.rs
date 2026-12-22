// codechi:test zit
use super::Verb;

#[test]
fn mcp_name_gives_each_verbs_tool_name() {
    let rows = [
        (Verb::Edit, "xiu_edit"),
        (Verb::EditFile, "xiu_edit_file"),
        (Verb::Write, "xiu_write"),
        (Verb::Rename, "xiu_rename"),
        (Verb::Move, "xiu_move"),
        (Verb::Inline, "xiu_inline"),
        (Verb::Delete, "xiu_delete"),
        (Verb::Batch, "xiu_batch"),
        (Verb::Undo, "xiu_undo"),
        (Verb::Stats, "xiu_stats"),
    ];
    for (verb, mcp) in rows {
        assert_eq!(verb.mcp_name(), mcp, "{verb:?}");
    }
}
