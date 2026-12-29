use super::tokenize::tokenize;
use super::inline_language::InlineLanguage;
use std::collections::HashSet;

type MarkBindings = fn(bool, &[(&str, usize)], &mut [bool], &mut [bool]);

pub(super) fn scan(text: &str, language: InlineLanguage, module_items: bool, mark: MarkBindings) -> Result<Vec<String>, String> {
    let (tokens, _) = tokenize(text, language)?;
    let mut bound = vec![false; tokens.len()];
    let mut explicit = vec![false; tokens.len()];
    mark(module_items, &tokens, &mut bound, &mut explicit);
    let mut seen = HashSet::new();
    let mut names = Vec::new();
    for (i, &(name, _)) in tokens.iter().enumerate() {
        if (explicit[i] || bound[i]) && identifier(&tokens, i, explicit[i], language) && seen.insert(name) {
            names.push(name.to_owned());
        }
    }
    Ok(names)
}

fn identifier(tokens: &[(&str, usize)], i: usize, explicit: bool, language: InlineLanguage) -> bool {
    if explicit && tokens[i].0 == "*" {
        return true;
    }
    let first = tokens[i].0.as_bytes()[0];
    if first.is_ascii_digit() || !crate::name_byte::name_byte(first, language == InlineLanguage::TypeScript) {
        return false;
    }
    explicit || !matches!(tokens.get(i.wrapping_sub(1)), Some(("." | "::" | "'", _)))
        && (!matches!(tokens.get(i + 1), Some(("(" | "{" | "::", _)))
            || matches!(tokens.get(i.wrapping_sub(1)), Some(("def" | "class", _))))
}
