// codechi:test zut
use crate::RemoveRefusal;

#[test]
fn remove_refusal_display_rows() {
    let rows: [(RemoveRefusal, &str); 3] = [
        (
            RemoveRefusal::EmptyRange {
                start_line: 7,
                end_line: 3,
            },
            "lines 7 to 3 are no range: the last line comes before the first",
        ),
        (
            RemoveRefusal::OutsideFile {
                start_line: 3,
                end_line: 5,
                line_count: 4,
            },
            "lines 3 to 5 are outside the file, which has 4 lines",
        ),
        (
            RemoveRefusal::NameNotInRange {
                name: "parse_args".to_string(),
                start_line: 12,
                end_line: 19,
            },
            "`parse_args` is not on lines 12 to 19",
        ),
    ];
    for (refusal, exact) in rows {
        assert_eq!(refusal.to_string(), exact, "{refusal:?}");
    }
}
