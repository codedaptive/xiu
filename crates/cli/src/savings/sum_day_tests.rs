// codechi:test zut
use super::{sum_day, DaySummary};

#[test]
fn sums_matching_valid_rows_flooring_each_saving() {
    let log = r#"{"folder":"a","time":"2026-12-01T12:00:00Z","verb":"write","baseline_tokens":11,"output_tokens":3}
{"folder":"a","time":"2026-12-01","verb":"write","baseline_tokens":1,"output_tokens":20}
{"folder":"a","time":"2026-12-01","verb":"edit","baseline_tokens":7,"output_tokens":2}
{"folder":"b","time":"2026-12-01","verb":"edit","baseline_tokens":9,"output_tokens":2}
{"folder":"a","time":"2026-12-02","verb":"edit","baseline_tokens":7,"output_tokens":2}
{"folder":"a","time":"2026-12-01","verb":"edit","output_tokens":2}
{"folder":"a","time":"2026-12-01","verb":42,"baseline_tokens":7,"output_tokens":2}
invalid"#;
    assert_eq!(sum_day(log, "a", "2026-12-01"), DaySummary {
        calls: [("write".into(), 2), ("edit".into(), 1)].into(), tokens_saved: 13,
    });
}
