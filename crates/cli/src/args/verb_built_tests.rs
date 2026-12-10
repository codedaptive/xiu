use super::Verb;

#[test]
fn is_built_is_true_for_every_verb_but_batch_and_undo() {
    let rows = [
        (Verb::Edit, true),
        (Verb::EditFile, true),
        (Verb::Write, true),
        (Verb::Rename, true),
        (Verb::Move, true),
        (Verb::Inline, true),
        (Verb::Delete, true),
        (Verb::Batch, false),
        (Verb::Undo, false),
        (Verb::Stats, true),
    ];
    for (verb, built) in rows {
        assert_eq!(verb.is_built(), built, "{verb:?}");
    }
}
