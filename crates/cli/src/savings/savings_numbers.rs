use super::{tokens_of, Savings};

/// The numbers of one tokens-saved line, from the credited files' characters and the answer's own characters.
pub fn savings_numbers(files: usize, baseline_chars: u64, output_chars: u64) -> Savings {
    let baseline_tokens = tokens_of(baseline_chars);
    let output_tokens = tokens_of(output_chars);
    let saved = baseline_tokens.saturating_sub(output_tokens);
    let percent = match baseline_tokens {
        0 => 0,
        b => saved * 100 / b,
    };
    Savings { files, baseline_tokens, output_tokens, saved, percent }
}
