const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "static", "struct", "trait", "true", "type", "unsafe", "use", "where", "while",
];
const RESERVED: &[&str] = &[
    "_", "self", "Self", "super", "abstract", "become", "box", "do", "final", "macro", "override",
    "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
];
const VARIANTS: &[&str] = &["Some", "None", "Ok", "Err"];

pub(super) fn rust_candidate(tokens: &[(&str, usize)], i: usize, depth: usize) -> bool {
    let (name, level) = tokens[i];
    !KEYWORDS.contains(&name) && !RESERVED.contains(&name) && !VARIANTS.contains(&name)
        && !(level > depth && matches!(tokens.get(i + 1), Some((":", _))))
}
