// codechi:test zut
use super::RefusedWhy;

fn name(why: RefusedWhy) -> &'static str {
    match why {
        RefusedWhy::OutsideRoot => "OutsideRoot",
        RefusedWhy::OutsideWalls => "OutsideWalls",
        RefusedWhy::Link => "Link",
        RefusedWhy::NotRegularFile => "NotRegularFile",
        RefusedWhy::RecordPath => "RecordPath",
        RefusedWhy::Record => "Record",
        RefusedWhy::OffUnix => "OffUnix",
        RefusedWhy::Other => "Other",
    }
}

#[test]
fn refused_why_values() {
    fn require_eq<T: Eq>() {}
    require_eq::<RefusedWhy>();

    let cases = [
        ("outside root", RefusedWhy::OutsideRoot, "OutsideRoot"),
        ("outside walls", RefusedWhy::OutsideWalls, "OutsideWalls"),
        ("link", RefusedWhy::Link, "Link"),
        ("not regular file", RefusedWhy::NotRegularFile, "NotRegularFile"),
        ("record path", RefusedWhy::RecordPath, "RecordPath"),
        ("record", RefusedWhy::Record, "Record"),
        ("off unix", RefusedWhy::OffUnix, "OffUnix"),
        ("other", RefusedWhy::Other, "Other"),
    ];
    for (row, why, expected) in cases {
        let copied = why;
        assert_eq!(format!("{why:?}"), expected, "{row}");
        assert_eq!(name(copied), format!("{why:?}"), "{row}");
        assert_eq!(copied, why, "{row}");
        assert_eq!(cases.iter().filter(|(_, other, _)| *other == why).count(), 1, "{row}");
    }
}
