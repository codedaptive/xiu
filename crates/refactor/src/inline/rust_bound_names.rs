use super::inline_language::InlineLanguage;
use super::rust_candidate::rust_candidate;
use super::rust_item::rust_item;
use super::rust_stop::rust_stop as stop;
use super::scan_bound_names::scan;

type Token<'a> = (&'a str, usize);

pub(super) fn rust_bound_names(text: &str, module_items: bool) -> Result<Vec<String>, String> {
    scan(text, InlineLanguage::Rust, module_items, bindings)
}

fn bindings(module_items: bool, tokens: &[Token], bound: &mut [bool], explicit: &mut [bool]) {
    for (i, &(word, depth)) in tokens.iter().enumerate() {
        let start = i + 1;
        if module_items || depth > 0 {
            rust_item(tokens, explicit, i);
        }
        match word {
            "let" => {
                let end = stop(tokens, start, depth, &["=", ";", "else"]);
                pattern(&tokens[start..end], &mut bound[start..end], depth);
            }
            "for" if !matches!(tokens.get(start), Some(("<", _))) => {
                let end = stop(tokens, start, depth, &["in", "{", ";"]);
                if matches!(tokens.get(end), Some(("in", _))) {
                    pattern(&tokens[start..end], &mut bound[start..end], depth);
                }
            }
            "impl" => generics(tokens, bound, start, depth),
            "trait" | "struct" | "enum" | "type" | "union" => generics(tokens, bound, start + 1, depth),
            "fn" => function(tokens, bound, start, depth),
            "|" if opens(&tokens[..i]) => {
                let end = stop(tokens, start, depth, &["|", ";"]);
                if matches!(tokens.get(end), Some(("|", _))) {
                    pattern(&tokens[start..end], &mut bound[start..end], depth);
                }
            }
            "=>" => arm(&tokens[..i], &mut bound[..i], depth),
            _ => {}
        }
    }
}

fn opens(before: &[Token]) -> bool {
    matches!(before.last(), None | Some(("(" | "[" | ":" | "," | "=" | "{" | ";" | "=>" | "move" | "return"
        | "&" | "mut" | "async", _)))
}

fn generic(tokens: &[Token], bound: &mut [bool], start: usize) {
    let name = start + usize::from(matches!(tokens.get(start), Some(("const", _))));
    if let Some(mark) = bound.get_mut(name) {
        *mark = true;
    }
}

fn generics(tokens: &[Token], bound: &mut [bool], start: usize, depth: usize) {
    if tokens.get(start) != Some(&("<", depth)) {
        return;
    }
    generic(tokens, bound, start + 1);
    let mut angles = 1;
    for (i, &(word, level)) in tokens.iter().enumerate().skip(start + 1) {
        if level < depth {
            return;
        }
        if level > depth {
            continue;
        }
        match (word, angles) {
            (",", 1) => generic(tokens, bound, i + 1),
            ("<", _) => angles += 1,
            (">", 1) => return,
            (">", _) => angles -= 1,
            _ => {}
        }
    }
}

fn function(tokens: &[Token], bound: &mut [bool], start: usize, depth: usize) {
    if matches!(tokens.get(start), Some(("(", _))) {
        return;
    }
    let mut angles = 0usize;
    for i in start..tokens.len() {
        let (word, level) = tokens[i];
        if level != depth {
            continue;
        }
        match (word, angles) {
            ("<", 0) | (",", 1) => {
                angles = 1;
                generic(tokens, bound, i + 1);
            }
            ("<", _) => angles += 1,
            (">", _) => angles = angles.saturating_sub(1),
            ("(", 0) => {
                let end = stop(tokens, i + 1, depth + 1, &[]);
                pattern(&tokens[i + 1..end], &mut bound[i + 1..end], depth + 1);
                return;
            }
            (";" | "{", 0) => return,
            _ => {}
        }
    }
}

fn arm(tokens: &[Token], bound: &mut [bool], depth: usize) {
    let mut start = 0;
    let mut end = tokens.len();
    for i in (0..tokens.len()).rev() {
        let (word, level) = tokens[i];
        if level < depth || (level == depth && word == ",") {
            start = i + 1;
            break;
        }
        if level == depth && word == "if" {
            end = i;
        }
        if level == depth && word == "=>" {
            start = stop(tokens, i + 1, depth, &["}"]).saturating_add(1);
            break;
        }
    }
    if start < end {
        pattern(&tokens[start..end], &mut bound[start..end], depth);
    }
}

fn pattern(tokens: &[Token], bound: &mut [bool], depth: usize) {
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
        if !annotation && angles == 0 && rust_candidate(tokens, i, depth) {
            bound[i] = true;
        }
    }
}
