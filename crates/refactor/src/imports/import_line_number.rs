use ting::ImportLine;

pub(crate) fn import_line_number(import: &ImportLine) -> usize {
    usize::try_from(import.line).unwrap_or(usize::MAX)
}
