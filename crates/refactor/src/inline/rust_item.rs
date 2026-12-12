use super::rust_stop::rust_stop as stop;

pub(super) fn rust_item(tokens: &[(&str, usize)], explicit: &mut [bool], i: usize) {
    let (word, depth) = tokens[i];
    let mut start = i + 1;
    match word {
        "use" => {
            let end = stop(tokens, start, depth, &[";"]);
            let open = tokens[..i].iter().rposition(|t| t.1 == depth.wrapping_sub(1));
            let in_mod = open.is_some_and(|k| k >= 2 && tokens[k].0 == "{" && tokens[k - 2].0 == "mod");
            if matches!(&tokens[start..end], [("self", _), ("::", _), ("*", _)])
                || (in_mod && matches!(&tokens[start..end], [("super", _), ("::", _), ("*", _)])) {
                return;
            }
            for j in start..end {
                if matches!(tokens.get(j + 1), Some(("," | "}" | ";", _))) && tokens[j].0 != "_" {
                    explicit[j] = true;
                }
            }
            return;
        }
        "static" if matches!(tokens.get(start), Some(("mut", _))) => start += 1,
        "macro_rules" if matches!(tokens.get(start), Some(("!", _))) => start += 1,
        "const" | "static" | "struct" | "enum" | "fn" | "type" | "trait" | "mod" | "union" => {}
        _ => return,
    }
    if let Some(mark) = explicit.get_mut(start) {
        *mark = true;
    }
}
