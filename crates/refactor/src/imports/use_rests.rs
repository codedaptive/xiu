pub(crate) fn use_rests(code: &str) -> impl Iterator<Item = &str> {
    code.match_indices("use").filter_map(move |(at, keyword)| {
        let rest = &code[at + keyword.len()..];
        let before = at == 0 || !crate::identifier_byte::identifier_byte(code.as_bytes()[at - 1]);
        let after = rest.starts_with(|c: char| c.is_whitespace() || c == '{');
        (before && after).then_some(rest)
    })
}
