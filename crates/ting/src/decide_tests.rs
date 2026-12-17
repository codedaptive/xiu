// codechi:test zut
use crate::decide::decide;
use crate::probe_exit::ProbeExit::{Other, UnknownCommand, Zero};

#[test]
fn decide_rows() {
    let rows: [(bool, &[_], bool); 7] = [
        (false, &[], false),
        (false, &[Zero], false),
        (true, &[], false),
        (true, &[Zero], true),
        (true, &[Zero, Zero, Zero], true),
        (true, &[Zero, UnknownCommand], false),
        (true, &[Other], false),
    ];
    for (found, exits, expected) in rows {
        assert_eq!(decide(found, exits), expected, "found {found}, exits {exits:?}");
    }
}
