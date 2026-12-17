// codechi:test zit
use super::{savings_line, Savings};

#[test]
fn savings_line_reads_exactly() {
    let rows = [
        (Savings { baseline_tokens: 540_252, output_tokens: 13_592, saved: 526_660 }, "[ccxiu] saved ≈ 526,660 tokens (estimate)"),
        (Savings { baseline_tokens: 999, output_tokens: 1_000, saved: 0 }, "[ccxiu] saved ≈ 0 tokens (estimate)"),
        (Savings { baseline_tokens: 1_000, output_tokens: 10, saved: 990 }, "[ccxiu] saved ≈ 990 tokens (estimate)"),
    ];
    for (savings, line) in rows {
        assert_eq!(savings_line(&savings), line, "{savings:?}");
    }
}
