use super::Verb;

const ROWS: [(Verb, &str, &str); 9] = [
    (Verb::Edit, "edit", "xiu_edit"),
    (Verb::EditFile, "edit-file", "xiu_edit_file"),
    (Verb::Write, "write", "xiu_write"),
    (Verb::Rename, "rename", "xiu_rename"),
    (Verb::Move, "move", "xiu_move"),
    (Verb::Inline, "inline", "xiu_inline"),
    (Verb::Delete, "delete", "xiu_delete"),
    (Verb::Batch, "batch", "xiu_batch"),
    (Verb::Undo, "undo", "xiu_undo"),
];

#[test]
fn all_lists_every_verb_in_order() {
    assert_eq!(Verb::ALL, ROWS.map(|(verb, _, _)| verb));
}

#[test]
fn cli_name_gives_each_verbs_word() {
    for (verb, cli, _) in ROWS {
        assert_eq!(verb.cli_name(), cli, "{verb:?}");
    }
}

#[test]
fn mcp_name_gives_each_verbs_tool_name() {
    for (verb, _, mcp) in ROWS {
        assert_eq!(verb.mcp_name(), mcp, "{verb:?}");
    }
}

#[test]
fn from_cli_name_finds_each_verb_and_nothing_else() {
    for verb in Verb::ALL {
        assert_eq!(Verb::from_cli_name(verb.cli_name()), Some(verb), "{verb:?}");
    }
    for unknown in ["serve", "edit_file", "xiu_edit", "Edit", ""] {
        assert_eq!(Verb::from_cli_name(unknown), None, "{unknown:?}");
    }
}

#[test]
fn from_mcp_name_finds_each_verb_and_nothing_else() {
    for verb in Verb::ALL {
        assert_eq!(Verb::from_mcp_name(verb.mcp_name()), Some(verb), "{verb:?}");
    }
    for unknown in ["edit", "xiu_edit-file", "xiu_serve", ""] {
        assert_eq!(Verb::from_mcp_name(unknown), None, "{unknown:?}");
    }
}
