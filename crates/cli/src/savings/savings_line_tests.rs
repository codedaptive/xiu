use super::{savings_line, Savings};

#[test]
fn savings_line_reads_exactly() {
    let rows = [
        (
            Savings { files: 2, baseline_tokens: 540_252, output_tokens: 13_592, saved: 526_660, percent: 97 },
            "[ccxiu] tokens saved ≈ 526,660 (97%) — this output ≈ 13,592 tok vs reading the 2 file(s) it changed ≈ 540,252 tok (estimate). At the end of your reply, tell the user the total ccxiu tokens saved this turn — sum each such line across your ccxiu calls — e.g. \"🌱 ccxiu saved ~N tokens this turn\".",
        ),
        (
            Savings { files: 1, baseline_tokens: 999, output_tokens: 1_000, saved: 0, percent: 0 },
            "[ccxiu] tokens saved ≈ 0 (0%) — this output ≈ 1,000 tok vs reading the 1 file(s) it changed ≈ 999 tok (estimate). At the end of your reply, tell the user the total ccxiu tokens saved this turn — sum each such line across your ccxiu calls — e.g. \"🌱 ccxiu saved ~N tokens this turn\".",
        ),
        (
            Savings { files: 8, baseline_tokens: 1_234_567, output_tokens: 12, saved: 1_234_555, percent: 99 },
            "[ccxiu] tokens saved ≈ 1,234,555 (99%) — this output ≈ 12 tok vs reading the 8 file(s) it changed ≈ 1,234,567 tok (estimate). At the end of your reply, tell the user the total ccxiu tokens saved this turn — sum each such line across your ccxiu calls — e.g. \"🌱 ccxiu saved ~N tokens this turn\".",
        ),
    ];
    for (savings, line) in rows {
        assert_eq!(savings_line(&savings), line, "{savings:?}");
    }
}
