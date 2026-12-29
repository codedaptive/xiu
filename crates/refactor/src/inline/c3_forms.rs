use super::form::Form;
use super::inline_language::InlineLanguage;
use super::tokenize::tokenize;
use crate::name_byte::name_byte;
use std::ops::Range;

type Token<'a> = (&'a str, usize);
const BINDING: &str = "a binding form refactor cannot read";

pub(super) fn c3_forms(text: &str, language: InlineLanguage) -> Result<Vec<Form>, String> {
    let (tokens, spans) = tokenize(text, language)?;
    let mut forms = Vec::new();
    for (i, &(word, depth)) in tokens.iter().enumerate() {
        let previous = tokens[..i].last().map(|t| t.0);
        if previous == Some(".") {
            continue;
        }
        match (language, word) {
            (InlineLanguage::TypeScript, "=>") => forms.push(arrow(&tokens, &spans, i)?),
            (InlineLanguage::Swift, "{") => forms.push(closure(&tokens, &spans, i)?),
            (InlineLanguage::Go, "map") if tokens[i + 1..].contains(&("{", depth)) => {
                return Err("a map key refactor cannot read".into());
            }
            _ => check_token(language, word, previous)?,
        }
    }
    forms.retain(|form| !form.names.is_empty());
    Ok(forms)
}

fn check_token(language: InlineLanguage, word: &str, previous: Option<&str>) -> Result<(), String> {
    match (language, word) {
        (InlineLanguage::Go, "func") | (InlineLanguage::TypeScript, "function" | "class") => Err(BINDING.into()),
        (InlineLanguage::TypeScript, "{") if previous == Some(")") => Err(BINDING.into()),
        (InlineLanguage::Swift | InlineLanguage::TypeScript, "/" | "<") if starts_expression(previous) => {
            Err("an ambiguous literal".into())
        }
        (InlineLanguage::Swift, "\"") if previous == Some("#") => Err("a raw string".into()),
        (InlineLanguage::Swift, "`" | "$" | "\\") | (InlineLanguage::TypeScript, "\\") => {
            Err("an escaped name".into())
        }
        _ => Ok(()),
    }
}

fn starts_expression(previous: Option<&str>) -> bool {
    !matches!(previous, Some(")" | "]" | "}" | "\""))
        && !previous.is_some_and(|word| name_byte(word.as_bytes()[0], true))
}

fn arrow(tokens: &[Token], spans: &[Range<usize>], arrow: usize) -> Result<Form, String> {
    let depth = tokens[arrow].1;
    let start = match tokens[..arrow].last() {
        Some((")", _)) => tokens[..arrow].iter().rposition(|&t| t == ("(", depth)).ok_or(BINDING)?,
        Some(_) => arrow - 1,
        None => return Err(BINDING.into()),
    };
    let end = (arrow + 1..tokens.len()).find(|&i| {
        tokens[i].1 < depth || tokens[i] == (",", depth)
    }).unwrap_or(tokens.len());
    let body = &tokens[arrow + 1..end];
    if body.is_empty() || body[0].0 == "{" || body.contains(&(":", depth)) {
        return Err(BINDING.into());
    }
    parameters(&tokens[start..arrow], spans[start].start..spans[end - 1].end, true)
}

fn closure(tokens: &[Token], spans: &[Range<usize>], open: usize) -> Result<Form, String> {
    let depth = tokens[open].1;
    let close = (open + 1..tokens.len()).find(|&i| tokens[i] == ("}", depth)).ok_or(BINDING)?;
    let separator = (open + 1..close).find(|&i| tokens[i] == ("in", depth + 1)).ok_or(BINDING)?;
    parameters(&tokens[open + 1..separator], spans[open].start..spans[close].end, false)
}

fn parameters(tokens: &[Token], scope: Range<usize>, dollar: bool) -> Result<Form, String> {
    let parameters = match tokens {
        [("(", _), inner @ .., (")", _)] => inner,
        other => other,
    };
    let mut names = Vec::new();
    for chunk in parameters.chunks(2) {
        let name = chunk[0].0;
        if !name_byte(name.as_bytes()[0], dollar) || chunk.get(1).is_some_and(|t| t.0 != ",") {
            return Err(BINDING.into());
        }
        names.push(name.to_owned());
    }
    Ok(Form { names, scopes: Vec::from([scope]), call_site: false })
}
