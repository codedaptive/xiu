pub(crate) fn odd_count(line: &str, delimiter: &str) -> bool {
    line.matches(delimiter).count() % 2 == 1
}
