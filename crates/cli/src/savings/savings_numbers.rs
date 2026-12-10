use super::{tokens_of, Savings};

/// The numbers of one counted call, from the credited files' characters and the answer's own characters.
pub fn savings_numbers(baseline_chars: u64, output_chars: u64) -> Savings {
    let baseline_tokens = tokens_of(baseline_chars);
    let output_tokens = tokens_of(output_chars);
    Savings { baseline_tokens, output_tokens, saved: baseline_tokens.saturating_sub(output_tokens) }
}
