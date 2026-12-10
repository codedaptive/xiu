//! to_eol: every line ending in a text, CRLF or bare LF, turned into one ending; a lone CR stays as it is.

use super::Eol;

pub fn to_eol(text: &str, eol: Eol) -> String {
    // CRLF first becomes LF, so each line break is one '\n'; a CR not followed by '\n' is untouched.
    let lf = text.replace("\r\n", "\n");
    match eol {
        Eol::Lf => lf,
        Eol::Crlf => lf.replace('\n', "\r\n"),
    }
}
