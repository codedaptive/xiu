use super::form::Form;
use super::tokenize::tokenize;
use super::word::word;
use super::inline_language::InlineLanguage;
use std::ops::Range;

type Token<'a> = (&'a str, usize);

pub(super) fn python_forms(text: &str) -> Result<Vec<Form>, String> {
    let (tokens, spans) = tokenize(text, InlineLanguage::Python)?;
    let mut forms = Vec::new();
    let mut bodies = Vec::new();
    let mut brackets = Vec::new();
    for (i, &(token, _)) in tokens.iter().enumerate() {
        match token {
            "lambda" => {
                if let Some((mut form, body)) = lambda(&tokens, &spans, i, text.len()) {
                    form.scopes.push(body.clone());
                    bodies.push(body);
                    forms.push(form);
                }
            }
            ":=" if i > 0 => forms.push(walrus(tokens[i - 1].0, spans[i].start, &bodies, text.len())),
            "(" | "[" | "{" => brackets.push((i, Vec::new())),
            "for" => {
                if let Some((_, clauses)) = brackets.last_mut() {
                    clauses.push(i);
                }
            }
            ")" | "]" | "}" => {
                if let Some((open, clauses)) = brackets.pop() {
                    forms.extend(comprehension(&tokens, &spans, open, i, &clauses));
                }
            }
            _ => {}
        }
    }
    Ok(forms)
}

fn walrus(name: &str, at: usize, bodies: &[Range<usize>], len: usize) -> Form {
    let body = bodies.iter().rev().find(|body| body.contains(&at));
    Form {
        names: vec![name.to_owned()],
        scopes: vec![body.cloned().unwrap_or(0..len)],
        call_site: body.is_none(),
    }
}

fn lambda(tokens: &[Token], spans: &[Range<usize>], start: usize, len: usize) -> Option<(Form, Range<usize>)> {
    let depth = tokens[start].1;
    let mut form = Form { names: Vec::new(), scopes: Vec::new(), call_site: false };
    let mut parameter = true;
    let mut nested = 0;
    for i in same_depth(tokens, start + 1, depth) {
        match tokens[i].0 {
            "lambda" => nested += 1,
            ":" if nested > 0 => nested -= 1,
            ":" => {
                let end = body_end(tokens, i + 1, depth).map_or(len, |j| spans[j].start);
                return Some((form, spans[i].end..end));
            }
            "," if nested == 0 => parameter = true,
            name if parameter && !word(name).is_empty() => {
                form.names.push(name.to_owned());
                form.scopes.push(spans[i].clone());
                parameter = false;
            }
            _ => {}
        }
    }
    None
}

fn body_end(tokens: &[Token], start: usize, depth: usize) -> Option<usize> {
    let mut nested = 0;
    for (i, &(token, level)) in tokens.iter().enumerate().skip(start) {
        if level < depth {
            return Some(i);
        }
        if level == depth {
            match token {
                "lambda" => nested += 1,
                ":" if nested > 0 => nested -= 1,
                "," | "for" if nested == 0 => return Some(i),
                _ => {}
            }
        }
    }
    None
}

fn same_depth<'a>(tokens: &'a [Token], start: usize, depth: usize) -> impl Iterator<Item = usize> + 'a {
    (start..tokens.len())
        .take_while(move |&i| tokens[i].1 >= depth)
        .filter(move |&i| tokens[i].1 == depth)
}

fn comprehension(
    tokens: &[Token],
    spans: &[Range<usize>],
    open: usize,
    close: usize,
    clauses: &[usize],
) -> Option<Form> {
    let depth = tokens[open].1 + 1;
    let mut names = Vec::new();
    let mut first = None;
    for &clause in clauses {
        let separator = same_depth(tokens, clause + 1, depth).find(|&i| tokens[i].0 == "in")?;
        first.get_or_insert(separator);
        for &(name, _) in &tokens[clause + 1..separator] {
            if !word(name).is_empty() {
                names.push(name.to_owned());
            }
        }
    }
    let first = first?;
    let end = same_depth(tokens, first + 1, depth)
        .find(|&i| matches!(tokens[i].0, "if" | "for"))
        .unwrap_or(close);
    Some(Form {
        names,
        scopes: vec![spans[open].end..spans[first].end, spans[end].start..spans[close].start],
        call_site: false,
    })
}
