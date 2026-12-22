// codechi:test zut
use super::Verb;

#[test]
fn from_mcp_name_finds_each_verb_and_nothing_else() {
    let rows = [
        ("xiu_edit", Some(Verb::Edit)),
        ("xiu_edit_file", Some(Verb::EditFile)),
        ("xiu_write", Some(Verb::Write)),
        ("xiu_rename", Some(Verb::Rename)),
        ("xiu_move", Some(Verb::Move)),
        ("xiu_inline", Some(Verb::Inline)),
        ("xiu_delete", Some(Verb::Delete)),
        ("xiu_batch", Some(Verb::Batch)),
        ("xiu_undo", Some(Verb::Undo)),
        ("xiu_stats", Some(Verb::Stats)),
        ("edit", None),
        ("xiu_edit-file", None),
        ("xiu_serve", None),
        ("", None),
    ];
    for (name, expected) in rows {
        assert_eq!(Verb::from_mcp_name(name), expected, "{name:?}");
    }
}
