use super::inline_language::InlineLanguage;
use super::python_bound_names::python_bound_names;
use super::rust_bound_names::rust_bound_names;

pub(super) fn bound_names(text: &str, language: InlineLanguage, module_items: bool) -> Result<Vec<String>, String> {
    match language {
        InlineLanguage::Rust => rust_bound_names(text, module_items),
        InlineLanguage::Python => python_bound_names(text, module_items),
        InlineLanguage::Go | InlineLanguage::Swift | InlineLanguage::TypeScript => {
            super::scan_bound_names::scan(text, language, module_items, c3_bindings)
        }
    }
}

type Token<'a> = (&'a str, usize);

fn c3_bindings(module_items: bool, tokens: &[Token], bound: &mut [bool], explicit: &mut [bool]) {
    for (i, &(word, depth)) in tokens.iter().enumerate() {
        if matches!(tokens[..i].last(), Some((".", _))) {
            continue;
        }
        match word {
            "(" => parameters(tokens, i, explicit),
            ":=" | "in" => preceding_names(tokens, i, explicit),
            "=>" if i > 0 => explicit[i - 1] = true,
            "import" if module_items => imports(tokens, i, bound),
            _ if depth == 0 && !module_items => {}
            "," if matches!(tokens.get(i + 2), Some(("=", _))) => explicit[i + 1] = true,
            "func" | "function" if matches!(tokens.get(i + 1), Some(("(", _))) => {}
            "let" | "var" | "const" | "func" | "function" | "class" | "type" | "struct" | "enum" | "interface" => {
                declarations(tokens, i + 1, explicit);
            }
            _ => {}
        }
    }
}

fn preceding_names(tokens: &[Token], mut end: usize, explicit: &mut [bool]) {
    while end > 0 {
        explicit[end - 1] = true;
        if end < 3 || tokens[end - 2].0 != "," {
            break;
        }
        end -= 2;
    }
}

fn declarations(tokens: &[Token], mut i: usize, explicit: &mut [bool]) {
    if let Some(("[" | "{" | "(", depth)) = tokens.get(i) {
        for j in i + 1..tokens.len() {
            if tokens[j].1 <= *depth {
                break;
            }
            explicit[j] = tokens[j].0 != "*";
        }
        return;
    }
    while i < tokens.len() {
        explicit[i] = tokens[i].0 != "*";
        if !matches!(tokens.get(i + 1), Some((",", _))) {
            break;
        }
        i += 2;
    }
}

fn parameters(tokens: &[Token], open: usize, explicit: &mut [bool]) {
    let depth = tokens[open].1;
    let Some(close) = (open + 1..tokens.len()).find(|&i| tokens[i].1 == depth) else {
        return;
    };
    let signature = matches!(&tokens[..open],
        [.., ("func" | "function", _)] | [.., ("func" | "function" | ")", _), _]);
    if !signature && !matches!(tokens.get(close + 1), Some(("=>" | "->" | "{" | ":", _))) {
        return;
    }
    let mut start = open + 1;
    while start < close {
        let end = (start..close).find(|&i| tokens[i] == (",", depth + 1)).unwrap_or(close);
        match &tokens[start..end] {
            [_, ("?", _), (":", _), ..] => explicit[start] = true,
            [_, _, (":", _), ..] => explicit[start + 1] = true,
            [("{" | "[", _), ..] => declarations(tokens, start, explicit),
            _ => explicit[start] = tokens[start].0 != "*",
        }
        start = end + 1;
    }
}

fn imports(tokens: &[Token], import: usize, bound: &mut [bool]) {
    let depth = tokens[import].1;
    for i in import + 1..tokens.len() {
        match tokens[i] {
            ("from" | ";" | "\"" | ")" | "}", d) if d == depth => break,
            ("as" | "type" | "func" | "struct" | "class" | "enum" | "{" | "(" | "," | "*", _) => {}
            (_, d) if d > depth => bound[i] = true,
            _ => {
                bound[i] = true;
                if !matches!(tokens.get(i + 1), Some(("," | ".", _))) {
                    break;
                }
            }
        }
    }
}
