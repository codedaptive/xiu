use super::with_commas::with_commas;
use super::Savings;

/// The tokens-saved line printed in a text answer, one line with no newline.
pub fn savings_line(s: &Savings) -> String {
    format!("[ccxiu] saved ≈ {} tokens (estimate)", with_commas(s.saved))
}
