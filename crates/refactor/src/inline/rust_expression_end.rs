use super::rust_stop::rust_stop as stop;

type Token<'a> = (&'a str, usize);

pub(super) fn rust_expression_end(tokens: &[Token], mut body: usize, depth: usize) -> usize {
    while let Some(open) = closure_start(tokens, body, depth) {
        let close = stop(tokens, open + 1, depth, &["|", ";", "=>"]);
        if tokens.get(close) != Some(&("|", depth)) {
            break;
        }
        body = close + 1;
    }
    if tokens.get(body) == Some(&("->", depth)) {
        body = stop(tokens, body + 1, depth, &["{"]);
    }
    let mut angles = 0usize;
    for i in body..tokens.len() {
        let (word, level) = tokens[i];
        if level < depth {
            return i;
        }
        if level != depth {
            continue;
        }
        match word {
            "<" if angles > 0 || i == body || tokens[i - 1].0 == "::" => angles += 1,
            ">" => angles = angles.saturating_sub(1),
            "," | ";" if angles == 0 => return i,
            _ => {}
        }
    }
    tokens.len()
}

fn closure_start(tokens: &[Token], mut i: usize, depth: usize) -> Option<usize> {
    while matches!(tokens.get(i), Some(("move" | "async" | "return" | "&" | "mut", _))) {
        i += 1;
    }
    (tokens.get(i) == Some(&("|", depth))).then_some(i)
}
