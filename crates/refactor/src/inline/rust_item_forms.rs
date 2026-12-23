use super::form::Form;
use super::rust_item::rust_item;
use super::rust_pattern_names::rust_pattern_names;
use super::rust_stop::rust_stop as stop;
use std::ops::Range;

type Token<'a> = (&'a str, usize);

pub(super) fn rust_item_forms(
    tokens: &[Token], spans: &[Range<usize>], forms: &mut Vec<Form>,
) -> Result<(), String> {
    let mut explicit = vec![false; tokens.len()];
    let mut blocks = Vec::new();
    let mut signature_end = 0;
    for (i, &(word, depth)) in tokens.iter().enumerate() {
        match word {
            "{" => blocks.push(i),
            "}" => { blocks.pop(); }
            _ => {}
        }
        let Some(&open) = blocks.last() else { continue };
        if i < signature_end {
            continue;
        }
        if word == "fn" && !matches!(tokens.get(i + 1), Some(("(", _))) {
            signature_end = function(tokens, spans, i, forms)?;
        }
        if depth != tokens[open].1 + 1 {
            continue;
        }
        let names = item_names(tokens, &mut explicit, i);
        if !names.is_empty() {
            let close = stop(tokens, open + 1, depth, &[]);
            let end = spans.get(close).ok_or("a pattern name refactor cannot read")?;
            forms.push(Form {
                names,
                scopes: Vec::from([spans[open].start..end.end]),
                call_site: false,
            });
        }
    }
    Ok(())
}

fn item_names(tokens: &[Token], explicit: &mut [bool], i: usize) -> Vec<String> {
    let end = match tokens[i].0 {
        "use" => stop(tokens, i + 1, tokens[i].1, &[";"]),
        _ => (i + 5).min(tokens.len()),
    };
    rust_item(tokens, explicit, i);
    let mut names = Vec::new();
    for j in i + 1..end {
        let word = tokens[j].0;
        if std::mem::take(&mut explicit[j])
            && (word == "*" || word.starts_with('_') || word.starts_with(char::is_alphabetic))
        {
            names.push(word.to_owned());
        }
    }
    names
}

fn function(
    tokens: &[Token], spans: &[Range<usize>], i: usize, forms: &mut Vec<Form>,
) -> Result<usize, String> {
    let depth = tokens[i].1;
    let mut names = Vec::new();
    let mut angles = 0usize;
    for j in i + 2..tokens.len() {
        let (word, level) = tokens[j];
        if level != depth {
            continue;
        }
        match (word, angles) {
            ("<", 0) | (",", 1) => {
                angles = 1;
                let skip = matches!(tokens.get(j + 1), Some(("const" | "'", _)));
                if let Some(&(name, _)) = tokens.get(j + 1 + usize::from(skip)) {
                    names.push(name.to_owned());
                }
            }
            ("<", _) => angles += 1,
            (">", _) => angles = angles.saturating_sub(1),
            ("(", 0) => {
                let end = stop(tokens, j + 1, depth + 1, &[]);
                names.extend(rust_pattern_names(&tokens[j + 1..end], depth + 1)?);
                let body = stop(tokens, end, depth, &["{", ";"]);
                if tokens.get(body) == Some(&("{", depth)) {
                    let close = stop(tokens, body + 1, depth + 1, &[]);
                    let last = spans.get(close).ok_or("a pattern name refactor cannot read")?;
                    forms.push(Form {
                        names,
                        scopes: Vec::from([spans[i].start..last.end]),
                        call_site: false,
                    });
                }
                return Ok(body);
            }
            _ => {}
        }
    }
    Ok(i)
}
