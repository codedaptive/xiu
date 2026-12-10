use super::Verb;

#[test]
fn is_built_is_true_for_the_symbol_verbs_only() {
    let rows = [
        (Verb::Edit, true),
        (Verb::EditFile, false),
        (Verb::Write, false),
        (Verb::Rename, true),
        (Verb::Move, true),
        (Verb::Inline, true),
        (Verb::Delete, true),
        (Verb::Batch, false),
        (Verb::Undo, false),
    ];
    for (verb, built) in rows {
        assert_eq!(verb.is_built(), built, "{verb:?}");
    }
}
