// codechi:test zut
use super::Verb;

#[test]
fn all_lists_every_verb_in_order() {
    let expected = [
        Verb::Edit,
        Verb::EditFile,
        Verb::Write,
        Verb::Rename,
        Verb::Move,
        Verb::Inline,
        Verb::Delete,
        Verb::Batch,
        Verb::Undo,
        Verb::Stats,
    ];
    assert_eq!(Verb::ALL, expected);
}
