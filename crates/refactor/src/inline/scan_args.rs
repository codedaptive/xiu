use std::ops::Range;
use super::language::Language;

pub(super) fn scan_args(
    content: &[u8],
    open: usize,
    name: &str,
    language: Language,
) -> Result<(usize, Vec<Range<usize>>), String> {
    let _ = (content, open, name, language);
    todo!()
}
