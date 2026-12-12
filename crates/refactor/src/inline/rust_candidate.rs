use super::known_name::known_name;
use super::language::Language;

pub(super) fn rust_candidate(tokens: &[(&str, usize)], i: usize, depth: usize) -> bool {
    let (name, level) = tokens[i];
    let reserved = ["_", "self", "Self", "super", "as", "abstract", "become", "box", "do", "final",
        "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen"];
    !reserved.contains(&name) && !known_name(name, false, Language::Rust)
        && !(level > depth && matches!(tokens.get(i + 1), Some((":", _))))
}
