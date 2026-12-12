pub(super) fn rust_stop(tokens: &[(&str, usize)], start: usize, depth: usize, ends: &[&str]) -> usize {
    (start..tokens.len()).find(|&i| {
        let (word, level) = tokens[i];
        level < depth || (level == depth && ends.contains(&word))
    }).unwrap_or(tokens.len())
}
