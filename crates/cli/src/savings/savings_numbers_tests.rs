use super::{savings_numbers, Savings};

#[test]
fn savings_numbers_gives_saved_and_percent() {
    let rows = [
        // (files, baseline chars, output chars) -> (B, X, N, P)
        ((1, 400, 100), (100, 25, 75, 75)),
        ((2, 2_161_007, 400), (540_252, 100, 540_152, 99)),
        // The output outweighs the baseline: saved is floored at 0.
        ((1, 40, 400), (10, 100, 0, 0)),
        // A baseline of 0 tokens gives 0%.
        ((1, 1, 0), (0, 0, 0, 0)),
        // P rounds down: 2 of 3 is 66%.
        ((3, 12, 4), (3, 1, 2, 66)),
    ];
    for ((files, baseline, output), (b, x, n, p)) in rows {
        let want = Savings { files, baseline_tokens: b, output_tokens: x, saved: n, percent: p };
        assert_eq!(savings_numbers(files, baseline, output), want, "{files} {baseline} {output}");
    }
}
