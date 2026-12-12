use super::known_name::known_name;
use super::language::Language;
use super::scan_bound_names::scan;

type Token<'a> = (&'a str, usize);

pub(super) fn rust_bound_names(text: &str, module_items: bool) -> Result<Vec<String>, String> {
    scan(text, Language::Rust, module_items, bindings)
}

fn bindings(module_items: bool, tokens: &[Token], bound: &mut [bool], explicit: &mut [bool]) {
    for (i, &(word, depth)) in tokens.iter().enumerate() {
        let start = i + 1;
        if module_items || depth > 0 {
            item(tokens, explicit, i);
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

fn item(tokens: &[Token], explicit: &mut [bool], i: usize) {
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

fn opens(before: &[Token]) -> bool {
    matches!(before.last(), None | Some(("(" | "[" | ":" | "," | "=" | "{" | ";" | "=>" | "move" | "return"
        | "&" | "mut" | "async", _)))
}

fn stop(tokens: &[Token], start: usize, depth: usize, ends: &[&str]) -> usize {
    (start..tokens.len()).find(|&i| {
        let (word, level) = tokens[i];
        level < depth || (level == depth && ends.contains(&word))
    }).unwrap_or(tokens.len())
}

fn function(tokens: &[Token], bound: &mut [bool], start: usize, depth: usize) {
    let mut angles = 0usize;
    for i in start..tokens.len() {
        let (word, level) = tokens[i];
        if level != depth {
            continue;
        }
        match word {
            "<" => angles += 1,
            ">" => angles = angles.saturating_sub(1),
            "(" if angles == 0 => {
                let end = stop(tokens, i + 1, depth + 1, &[]);
                pattern(&tokens[i + 1..end], &mut bound[i + 1..end], depth + 1);
                return;
            }
            ";" | "{" if angles == 0 => return,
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
        if !annotation && angles == 0 && candidate(tokens, i, depth) {
            bound[i] = true;
        }
    }
}

fn candidate(tokens: &[Token], i: usize, depth: usize) -> bool {
    let (name, level) = tokens[i];
    let reserved = ["_", "self", "Self", "super", "as", "abstract", "become", "box", "do", "final",
        "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen"];
    !reserved.contains(&name) && !known_name(name, false, Language::Rust)
        && !(level > depth && matches!(tokens.get(i + 1), Some((":", _))))
}
