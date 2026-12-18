// codechi:test zut
use super::summary_due;

#[test]
fn marker_matches_whole_line_for_day_and_repository() {
    for (text, due) in [
        ("", true), ("2026-12-01 abcd", true), ("2026-12-02 abc", true),
        ("2026-12-01 def\n2026-12-01 abc\n", false),
    ] {
        assert_eq!(summary_due(text, "2026-12-01", "abc"), due, "{text:?}");
    }
}
