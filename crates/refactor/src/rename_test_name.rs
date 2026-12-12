// THE TEST-NAME WORD RULE, kept alone in this file so a different answer changes only this file: a word is bounded
// by the name's edges or `_`, and matching is case-sensitive.

/// Replaces every whole-word occurrence of `old` in the test name `name` with `new`, left to right and
/// non-overlapping. None when there is none, or when `old` is empty.
pub(crate) fn rename_test_name(name: &str, old: &str, new: &str) -> Option<String> {
    if old.is_empty() {
        return None;
    }
    let bytes = name.as_bytes();
    let mut out = String::with_capacity(name.len());
    let mut copied = 0;
    let mut at = 0;
    let mut found = false;
    while let Some(offset) = name[at..].find(old) {
        let start = at + offset;
        let end = start + old.len();
        let bounded_before = start == 0 || bytes[start - 1] == b'_';
        let bounded_after = end == bytes.len() || bytes[end] == b'_';
        if bounded_before && bounded_after {
            out.push_str(&name[copied..start]);
            out.push_str(new);
            copied = end;
            at = end;
            found = true;
        } else {
            at = start + name[start..].chars().next().map_or(1, char::len_utf8);
        }
    }
    found.then(|| out + &name[copied..])
}
