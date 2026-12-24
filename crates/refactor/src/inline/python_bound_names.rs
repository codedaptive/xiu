use super::inline_language::InlineLanguage;
use super::scan_bound_names::scan;

type Token<'a> = (&'a str, usize);

pub(super) fn python_bound_names(text: &str, module_items: bool) -> Result<Vec<String>, String> {
    scan(text, InlineLanguage::Python, module_items, bindings)
}

fn bindings(module_items: bool, tokens: &[Token], bound: &mut [bool], explicit: &mut [bool]) {
    let mut start = 0;
    for line in tokens.split(|t| t.0 == "\n") {
        let mut local = module_items || line.first() == Some(&(" ", 0));
        for part in line.split(|t| *t == (";", 0)) {
            let marks = &mut bound[start..start + part.len()];
            expressions(part, marks);
            let body = suite(part, marks, local);
            local |= body > 0;
            if local {
                statement(&part[body..], &mut marks[body..], &mut explicit[start + body..start + part.len()]);
            }
            start += part.len() + 1;
        }
    }
    for ((name, _), mark) in tokens.iter().zip(bound) {
        *mark &= !KEYWORDS.contains(name);
    }
}

const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in",
    "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];

fn expressions(tokens: &[Token], bound: &mut [bool]) {
    let mut alias = false;
    for (i, &(name, depth)) in tokens.iter().enumerate() {
        let start = i + 1;
        match name {
            "def" => {
                if let Some(open) = (start..tokens.len()).find(|&j| tokens[j] == ("(", depth)) {
                    parameters(tokens, bound, open + 1, depth + 1, false);
                }
            }
            "lambda" => parameters(tokens, bound, start, depth, true),
            "for" => {
                if let Some(end) = (start..tokens.len()).find(|&j| tokens[j] == ("in", depth)) {
                    bound[start..end].fill(true);
                }
            }
            "with" | "except" => alias = true,
            "as" if alias => {
                let end = (start..tokens.len()).find(|&j| matches!(tokens[j], ("," | ":", 0))).unwrap_or(tokens.len());
                bound[start..end].fill(true);
            }
            ":=" if i > 0 => bound[i - 1] = true,
            _ => {}
        }
    }
}

fn parameters(tokens: &[Token], bound: &mut [bool], start: usize, depth: usize, lambda: bool) {
    let mut target = true;
    let mut nested = 0usize;
    for i in start..tokens.len() {
        let (word, level) = tokens[i];
        if level < depth {
            break;
        }
        if level > depth {
            continue;
        }
        match word {
            "lambda" => nested += 1,
            ":" if nested > 0 => nested -= 1,
            ":" if lambda => break,
            ":" | "=" => target = false,
            "," if nested == 0 => target = true,
            _ if target => bound[i] = true,
            _ => {}
        }
    }
}

fn suite(tokens: &[Token], bound: &mut [bool], local: bool) -> usize {
    let first = usize::from(tokens.first() == Some(&(" ", 0)));
    let Some(&(head, _)) = tokens.get(first) else { return 0 };
    let Some(colon) = tokens.iter().position(|t| *t == (":", 0)) else { return 0 };
    let declaration = first + usize::from(head == "async");
    if local && matches!(tokens.get(declaration), Some(("def" | "class", _))) && declaration + 1 < colon {
        bound[declaration + 1] = true;
    }
    if head == "case" {
        for i in first + 1..colon {
            bound[i] |= tokens[i + 1].0 != "=";
        }
    }
    match head {
        "def" | "class" | "async" => colon + 1,
        "if" | "elif" | "else" | "for" | "while" | "with" | "try" | "except" | "finally" | "case" => colon + 1,
        _ => 0,
    }
}

fn statement(tokens: &[Token], bound: &mut [bool], explicit: &mut [bool]) {
    let mut start = 0;
    for (i, &(word, depth)) in tokens.iter().enumerate() {
        if depth != 0 {
            continue;
        }
        match word {
            "import" => return imports(&tokens[i + 1..], &mut explicit[i + 1..]),
            "lambda" => break,
            ":" if i > 0 => bound[i - 1] = true,
            "=" => {
                for j in start..i {
                    if tokens[j] == (":", 0) {
                        break;
                    }
                    bound[j] = true;
                }
                start = i + 1;
            }
            _ => {}
        }
    }
}

fn imports(tokens: &[Token], bound: &mut [bool]) {
    let mut start = 0;
    for item in tokens.split(|t| t.0 == ",") {
        let index = item.iter().position(|t| t.0 == "as").map(|i| i + 1)
            .or_else(|| item.iter().position(|t| t.0 != "("));
        if let Some(i) = index.filter(|&i| i < item.len()) {
            bound[start + i] = true;
        }
        start += item.len() + 1;
    }
}
