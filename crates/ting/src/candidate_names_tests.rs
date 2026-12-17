// codechi:test zut
use crate::candidate_names::candidate_names;

#[test]
fn candidate_names_rows() {
    let rows: [(bool, Option<&str>, &[&str]); 4] = [
        (false, Some(".EXE"), &["ccting"]),
        (true, None, &["ccting.exe"]),
        (true, Some(".COM;.EXE;.BAT"), &["ccting.exe", "ccting.COM", "ccting.BAT"]),
        (true, Some(";.cmd;"), &["ccting.exe", "ccting.cmd"]),
    ];
    for (windows, pathext, expected) in rows {
        assert_eq!(candidate_names(windows, pathext), expected, "windows {windows}, pathext {pathext:?}");
    }
}
