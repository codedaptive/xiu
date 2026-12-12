pub(super) fn moved_start_line(lines: &[&str], mut start: usize) -> usize {
    while start > 1 && start <= lines.len() {
        let above = lines[start - 2].trim_start();
        if !["#[", "@", "///"].iter().any(|prefix| above.starts_with(prefix)) { break; }
        start -= 1;
    }
    start
}
