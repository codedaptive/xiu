// codechi:test zut
use super::Verb;

#[test]
fn from_cli_name_finds_each_verb_and_nothing_else() {
    let rows = [
        ("edit", Some(Verb::Edit)),
        ("edit-file", Some(Verb::EditFile)),
        ("write", Some(Verb::Write)),
        ("rename", Some(Verb::Rename)),
        ("move", Some(Verb::Move)),
        ("inline", Some(Verb::Inline)),
        ("delete", Some(Verb::Delete)),
        ("batch", Some(Verb::Batch)),
        ("undo", Some(Verb::Undo)),
        ("stats", Some(Verb::Stats)),
        ("serve", None),
        ("edit_file", None),
        ("xiu_edit", None),
        ("Edit", None),
        ("", None),
    ];
    for (name, expected) in rows {
        assert_eq!(Verb::from_cli_name(name), expected, "{name:?}");
    }
}
