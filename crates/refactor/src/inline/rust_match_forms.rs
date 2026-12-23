use super::form::Form;
use super::rust_expression_end::rust_expression_end;
use super::rust_pattern_names::rust_pattern_names;
use super::rust_stop::rust_stop as stop;
use std::ops::Range;

type Token<'a> = (&'a str, usize);

pub(super) fn rust_match_forms(
    tokens: &[Token], spans: &[Range<usize>], i: usize, forms: &mut Vec<Form>,
) -> Result<(), String> {
    let depth = tokens[i].1 + 1;
    let open = stop(tokens, i + 1, depth - 1, &["{"]);
    let mut start = open + 1;
    while tokens.get(start).is_some_and(|t| t.1 == depth) {
        let pattern_end = stop(tokens, start, depth, &["if", "=>"]);
        let arrow = stop(tokens, pattern_end, depth, &["=>"]);
        if tokens[pattern_end..arrow].iter().any(|t| t.0 == "let") {
            return Err("an if let in a match guard".into());
        }
        if tokens.get(arrow) != Some(&("=>", depth)) {
            return Err("a pattern name refactor cannot read".into());
        }
        let end = arm_end(tokens, arrow + 1, depth);
        forms.push(Form {
            names: rust_pattern_names(&tokens[start..pattern_end], depth)?,
            scopes: Vec::from([spans[start].start..spans[end - 1].end]),
            call_site: false,
        });
        start = end + usize::from(tokens.get(end) == Some(&(",", depth)));
    }
    Ok(())
}

fn arm_end(tokens: &[Token], start: usize, depth: usize) -> usize {
    let start = match &tokens[start..] {
        [("'", _), _, (":", _), ..] => start + 3,
        _ => start,
    };
    match tokens.get(start).map(|t| t.0) {
        Some("{" | "if" | "match" | "loop" | "while" | "for" | "unsafe") => block_end(tokens, start, depth),
        Some("async") if matches!(&tokens[start + 1..], [("{", _), ..] | [("move", _), ("{", _), ..]) => {
            block_end(tokens, start, depth)
        }
        _ => rust_expression_end(tokens, start, depth),
    }
}

fn block_end(tokens: &[Token], mut start: usize, depth: usize) -> usize {
    loop {
        let open = stop(tokens, start, depth, &["{"]);
        let close = stop(tokens, open + 1, depth + 1, &[]);
        let end = (close + 1).min(tokens.len());
        if matches!(tokens.get(end), Some(("." | "?", _))) {
            return rust_expression_end(tokens, end, depth);
        }
        if tokens.get(start) != Some(&("if", depth)) || tokens.get(end) != Some(&("else", depth)) {
            return end;
        }
        start = end + 1;
    }
}
