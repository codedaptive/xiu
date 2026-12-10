use super::Verb;

#[test]
fn is_built_is_true_for_every_verb() {
    let rows = [
        (Verb::Edit, true),
        (Verb::EditFile, true),
        (Verb::Write, true),
        (Verb::Rename, true),
        (Verb::Move, true),
        (Verb::Inline, true),
        (Verb::Delete, true),
        (Verb::Batch, true),
        (Verb::Undo, true),
        (Verb::Stats, true),
    ];
    for (verb, built) in rows {
        assert_eq!(verb.is_built(), built, "{verb:?}");
    }
}
