type Token<'a> = (&'a str, usize);

pub(super) fn rust_pattern_names(tokens: &[Token], depth: usize) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    let mut annotation = false;
    let mut angles = 0usize;
    for (i, &(word, level)) in tokens.iter().enumerate() {
        if level == depth {
            match word {
                ":" => annotation = true,
                "<" => angles += 1,
                ">" => angles = angles.saturating_sub(1),
                "," if angles == 0 => annotation = false,
                _ => {}
            }
        }
        if !annotation && angles == 0 && binding(tokens, i, depth)? {
            names.push(word.to_owned());
        }
    }
    Ok(names)
}

fn binding(tokens: &[Token], i: usize, depth: usize) -> Result<bool, String> {
    let (name, level) = tokens[i];
    let next = tokens.get(i + 1).map(|token| token.0);
    if matches!(name, "_" | "ref" | "mut" | "box" | "true" | "false" | "Some" | "None" | "Ok" | "Err")
        || matches!(tokens[..i].last(), Some(("::", _)))
        || matches!(next, Some("::" | "{" | "(" | "!"))
        || (level > depth && next == Some(":"))
    {
        return Ok(false);
    }
    match name.chars().next() {
        Some('_') => Ok(true),
        Some(c) if !c.is_alphabetic() => Ok(false),
        Some(c) if c.is_lowercase() || next == Some("@") => Ok(true),
        _ => Err("a pattern name refactor cannot read".into()),
    }
}
