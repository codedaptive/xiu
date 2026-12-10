/// The files crate's line ending as the label an answer reports.
pub(crate) fn eol_label(eol: files::Eol) -> crate::Eol {
    match eol {
        files::Eol::Lf => crate::Eol::Lf,
        files::Eol::Crlf => crate::Eol::Crlf,
    }
}
