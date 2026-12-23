// codechi:test zut
use super::{savings_numbers, Savings};

#[test]
fn savings_numbers_gives_baseline_output_and_saved() {
    let rows = [
        // (baseline chars, output chars) -> (B, X, N)
        ((400, 100), (100, 25, 75)),
        ((2_161_007, 400), (540_252, 100, 540_152)),
        // The output outweighs the baseline: saved is floored at 0.
        ((40, 400), (10, 100, 0)),
        ((1, 0), (0, 0, 0)),
        // Half up: 6 characters are 2 tokens, 2 characters are 1.
        ((6, 2), (2, 1, 1)),
    ];
    for ((baseline, output), (b, x, n)) in rows {
        let want = Savings { baseline_tokens: b, output_tokens: x, saved: n };
        assert_eq!(savings_numbers(baseline, output), want, "{baseline} {output}");
    }
}
