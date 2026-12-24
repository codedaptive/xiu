use super::form::Form;
use super::rust_expression_end::rust_expression_end;
use super::rust_item_forms::rust_item_forms;
use super::rust_match_forms::rust_match_forms;
use super::rust_pattern_names::rust_pattern_names;
use super::rust_stop::rust_stop as stop;
use super::tokenize::tokenize;
use super::inline_language::InlineLanguage;
use std::ops::Range;

type Token<'a> = (&'a str, usize);

pub(super) fn rust_forms(text: &str) -> Result<Vec<Form>, String> {
    let (tokens, spans) = tokenize(text, InlineLanguage::Rust)?;
    let mut forms = Vec::new();
    let mut closure_body = None;
    for (i, &(word, depth)) in tokens.iter().enumerate() {
        match word {
            "|" if closure_body.is_some_and(|body| i < body) => {}
            "|" if closure_body == Some(i) || opens(&tokens[..i]) => {
                let close = stop(&tokens, i + 1, depth, &["|", ";", "=>"]);
                if tokens.get(close) != Some(&("|", depth)) {
                    continue;
                }
                closure_body = Some(close + 1);
                let names = rust_pattern_names(&tokens[i + 1..close], depth)?;
                let end = rust_expression_end(&tokens, close + 1, depth);
                forms.push(Form {
                    names,
                    scopes: Vec::from([spans[i].start..spans[end - 1].end]),
                    call_site: false,
                });
            }
            "match" => rust_match_forms(&tokens, &spans, i, &mut forms)?,
            "if" if matches!(tokens.get(i + 1), Some(("let", _))) => {
                forms.push(if_let(&tokens, &spans, i)?);
            }
            "let" if chained(&tokens[..i], &spans[..i]) => {
                return Err("a let chain".into());
            }
            _ => {}
        }
    }
    rust_item_forms(&tokens, &spans, &mut forms)?;
    forms.retain(|form| !form.names.is_empty());
    Ok(forms)
}

fn opens(before: &[Token]) -> bool {
    matches!(before.last(), None | Some(("(" | "[" | ":" | "," | "=" | "{" | ";" | "=>" | "move"
        | "return" | "&" | "mut" | "async", _)))
}

fn chained(before: &[Token], spans: &[Range<usize>]) -> bool {
    matches!(before, [.., ("&", _), ("&", _)])
        && spans[before.len() - 2].end == spans[before.len() - 1].start
}

fn if_let(tokens: &[Token], spans: &[Range<usize>], i: usize) -> Result<Form, String> {
    let depth = tokens[i].1;
    let start = i + 2;
    let eq = (start..tokens.len()).find(|&j| {
        tokens[j] == ("=", depth) && tokens[j - 1].0 != ".."
    }).ok_or("a pattern name refactor cannot read")?;
    let open = stop(tokens, eq + 1, depth, &["{"]);
    if tokens.get(open) != Some(&("{", depth)) || eq == start {
        return Err("a pattern name refactor cannot read".into());
    }
    let mut operand = eq + 1;
    while tokens[operand].0 == "&" {
        operand += 1;
    }
    if (operand + 3..=open).any(|j| tokens[j - 1].1 == depth && chained(&tokens[..j], &spans[..j])) {
        return Err("a let chain".into());
    }
    let close = stop(tokens, open + 1, depth + 1, &[]);
    let block = spans.get(close).ok_or("a pattern name refactor cannot read")?;
    Ok(Form {
        names: rust_pattern_names(&tokens[start..eq], depth)?,
        scopes: vec![spans[start].start..spans[eq - 1].end, spans[open].start..block.end],
        call_site: false,
    })
}
