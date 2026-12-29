use super::ends_in_closed_range::ends_in_closed_range;
use crate::identifier_byte::identifier_byte;
use std::ops::Range;

type Code<'a> = [(&'a str, u32)];
type Locals<'a> = Vec<(&'a str, Range<usize>)>;

pub(super) fn swift_dependencies<'a>(code: &Code<'a>) -> Vec<(&'a str, Option<&'a str>)> {
    let locals = bindings(code);
    let mut uses = Vec::new();
    for (i, &(word, _)) in code.iter().enumerate() {
        if !identifier_byte(word.as_bytes()[0]) || label(code, i) { continue; }
        let receiver = match &code[..i] {
            [.., (name, _), (".", _)] if !ends_in_closed_range(&code[..i]) => Some(*name),
            _ if locals.iter().any(|(name, scope)| *name == word && scope.contains(&i)) => continue,
            _ => None,
        };
        uses.push((word, receiver));
    }
    uses
}

fn label(code: &Code<'_>, i: usize) -> bool {
    matches!((&code[..i], &code[i + 1..]),
        ([.., ("(" | ",", _)], [(":", _), ..])
        | ([.., ("(" | ",", _)], [(_, _), (":", _), ..]))
}

fn bindings<'a>(code: &Code<'a>) -> Locals<'a> {
    let mut locals = Vec::new();
    let mut blocks = Vec::new();
    for (i, &(word, _)) in code.iter().enumerate() {
        let scope = blocks.last().cloned().unwrap_or(0..code.len());
        match word {
            "{" => {
                let block = i + 1..close(code, i);
                closure_parameters(code, block.clone(), &mut locals);
                blocks.push(block);
            }
            "}" => { blocks.pop(); }
            "func" | "init" | "subscript" => {
                if word == "func" { declare(code, i + 1, scope, &mut locals); }
                parameters(code, i, &mut locals);
            }
            "struct" | "class" | "enum" | "actor" | "typealias" | "protocol" => {
                declare(code, i + 1, scope, &mut locals);
            }
            "let" | "var" | "for" => variable(code, i, scope.end, &mut locals),
            _ => {}
        }
    }
    locals
}

fn declare<'a>(code: &Code<'a>, i: usize, scope: Range<usize>, locals: &mut Locals<'a>) {
    if let Some(&(name, _)) = code.get(i) {
        locals.push((name, if scope.start == 0 { i..i + 1 } else { scope }));
    }
}

fn close(code: &Code<'_>, open: usize) -> usize {
    let mut depth = 0;
    for (i, &(word, _)) in code.iter().enumerate().skip(open) {
        match word {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" if depth == 1 => return i,
            ")" | "]" | "}" => depth -= 1,
            _ => {}
        }
    }
    code.len()
}

fn parameters<'a>(code: &Code<'a>, i: usize, locals: &mut Locals<'a>) {
    let Some(open) = (i + 1..code.len()).find(|&j| code[j].0 == "(") else { return };
    let end = close(code, open);
    let Some(body) = (end..code.len()).find(|&j| code[j].0 == "{") else { return };
    parameter_list(code, open + 1..end, body + 1..close(code, body), locals);
}

fn parameter_list<'a>(code: &Code<'a>, params: Range<usize>, scope: Range<usize>, locals: &mut Locals<'a>) {
    let mut j = params.start;
    let mut before_type = true;
    while j < params.end {
        match code[j].0 {
            "(" | "[" | "{" => j = close(code, j),
            "," => before_type = true,
            ":" if before_type => {
                let name = code[j - 1].0;
                locals.push((name, j - 1..j));
                locals.push((name, scope.clone()));
                before_type = false;
            }
            _ => {}
        }
        j += 1;
    }
}

fn closure_parameters<'a>(code: &Code<'a>, block: Range<usize>, locals: &mut Locals<'a>) {
    let mut j = block.start;
    if j < block.end && code[j].0 == "(" {
        let end = close(code, j);
        if end + 1 < block.end && code[end + 1].0 == "in" {
            parameter_list(code, j + 1..end, end + 2..block.end, locals);
        }
        return;
    }
    let mut names = Vec::new();
    while j + 1 < block.end && identifier_byte(code[j].0.as_bytes()[0]) {
        names.push(code[j].0);
        match code[j + 1].0 {
            "," => j += 2,
            "in" => {
                locals.extend(names.into_iter().map(|name| (name, block.clone())));
                break;
            }
            _ => break,
        }
    }
}

fn variable<'a>(code: &Code<'a>, i: usize, end: usize, locals: &mut Locals<'a>) {
    let Some(&(name, _)) = code.get(i + 1) else { return };
    if matches!((&code[..i], &code[i + 2..]), ([.., ("guard", _)], [("else", _), ..])) { return; }
    let conditional = code[i].0 == "for" || matches!(&code[..i], [.., ("if" | "while", _)]);
    let mut j = i + 2;
    while j < end {
        match code[j].0 {
            "{" if conditional => {
                if j > i + 2 { locals.push((name, i + 1..i + 2)); }
                locals.push((name, j + 1..close(code, j)));
                return;
            }
            ";" => break,
            _ if code[j].1 != code[j - 1].1 && code[j - 1].0 != "=" => break,
            "(" | "[" | "{" => j = close(code, j),
            _ => {}
        }
        j += 1;
    }
    locals.push((name, i + 1..i + 2));
    locals.push((name, j..end));
}
