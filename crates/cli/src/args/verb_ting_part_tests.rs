use super::Verb;
use ting::Part;

#[test]
fn ting_part_follows_the_needs_ting_column() {
    let rows = [
        (Verb::Edit, Some(Part::A)),
        (Verb::EditFile, None),
        (Verb::Write, None),
        (Verb::Rename, Some(Part::B)),
        (Verb::Move, Some(Part::C)),
        (Verb::Inline, Some(Part::C)),
        (Verb::Delete, Some(Part::B)),
        (Verb::Batch, None),
        (Verb::Undo, None),
        (Verb::Stats, None),
    ];
    for (verb, part) in rows {
        assert_eq!(verb.ting_part(), part, "{verb:?}");
    }
}
