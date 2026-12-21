// codechi:test zut
use crate::{line_span, LinesChanged};

#[test]
fn line_span_names_first_and_last_line() {
    let rows = [
        ("a\nb\n", 0, 4, Some((1, 2))),
        ("a\nb", 0, 3, Some((1, 2))),
        ("", 0, 0, None),
        ("a\nb\nc\n", 2, 3, Some((2, 2))),
        ("a\n", 2, 2, Some((1, 1))),
        ("a\nb\n", 0, 2, Some((1, 1))),
    ];
    for (text, start, end, want) in rows {
        assert_eq!(line_span(text, start, end), LinesChanged(want), "{text:?} {start} {end}");
    }
}
