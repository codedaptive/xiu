/// The files crate's line ending as the label an answer reports.
pub fn eol_label(eol: files::Eol) -> edits::Eol {
    match eol {
        files::Eol::Lf => edits::Eol::Lf,
        files::Eol::Crlf => edits::Eol::Crlf,
    }
}
