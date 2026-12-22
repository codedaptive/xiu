// codechi:test zut
use super::Verb;

#[test]
fn cli_name_gives_each_verbs_word() {
    let rows = [
        (Verb::Edit, "edit"),
        (Verb::EditFile, "edit-file"),
        (Verb::Write, "write"),
        (Verb::Rename, "rename"),
        (Verb::Move, "move"),
        (Verb::Inline, "inline"),
        (Verb::Delete, "delete"),
        (Verb::Batch, "batch"),
        (Verb::Undo, "undo"),
        (Verb::Stats, "stats"),
    ];
    for (verb, cli) in rows {
        assert_eq!(verb.cli_name(), cli, "{verb:?}");
    }
}
