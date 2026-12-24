use crate::raw_lines::raw_lines;

pub fn line_count(bytes: &[u8]) -> usize {
    raw_lines(bytes).count()
}
