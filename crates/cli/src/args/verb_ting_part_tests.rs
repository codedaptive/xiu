// codechi:test zut
use super::Verb;
use ting::Part;

#[test]
fn ting_parts_follows_the_needs_ting_column() {
    let rows: &[(Verb, &[Part])] = &[
        (Verb::Edit, &[Part::A]),
        (Verb::EditFile, &[]),
        (Verb::Write, &[]),
        (Verb::Rename, &[Part::B]),
        (Verb::Move, &[Part::B, Part::C]),
        (Verb::Inline, &[Part::C]),
        (Verb::Delete, &[Part::B]),
        (Verb::Batch, &[]),
        (Verb::Undo, &[]),
        (Verb::Stats, &[]),
    ];
    for &(verb, parts) in rows {
        assert_eq!(verb.ting_parts(), parts, "{verb:?}");
    }
}
