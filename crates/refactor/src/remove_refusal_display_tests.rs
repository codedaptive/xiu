// codechi:test zut
use crate::RemoveRefusal;

#[test]
fn remove_refusal_display_rows() {
    let rows: [(RemoveRefusal, &[&str]); 3] = [
        (
            RemoveRefusal::EmptyRange {
                start_line: 7,
                end_line: 3,
            },
            &["7", "3"],
        ),
        (
            RemoveRefusal::OutsideFile {
                start_line: 3,
                end_line: 5,
                line_count: 4,
            },
            &["3", "5", "4"],
        ),
        (
            RemoveRefusal::NameNotInRange {
                name: "parse_args".to_string(),
                start_line: 12,
                end_line: 19,
            },
            &["parse_args", "12", "19"],
        ),
    ];
    for (refusal, tokens) in rows {
        let text = refusal.to_string();
        for token in tokens {
            assert!(text.contains(token), "{refusal:?}: {text:?} lacks {token:?}");
        }
    }
}
