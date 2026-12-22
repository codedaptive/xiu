// codechi:test zut
use super::shift_members;
use ting::Orphan;

#[test]
fn shift_includes_the_removed_run() {
    let member = Orphan {
        id: "f".into(), name: "f".into(), kind: "function".into(), file: "a.py".into(),
        start_line: 3, end_line: 4,
    };
    for (id, file, start_line, end_line, expected) in [
        ("g", "a.py", 6, 7, (3, 4)),
        ("h", "a.py", 1, 2, (0, 2)),
        ("i", "b.py", 6, 7, (6, 7)),
        ("f", "a.py", 3, 4, (3, 4)),
    ] {
        let mut members = [Orphan {
            id: id.into(), name: id.into(), file: file.into(), start_line, end_line, ..member.clone()
        }];
        shift_members(&mut members, &member, 2);
        assert_eq!((members[0].start_line, members[0].end_line), expected, "{id}");
    }
}
