use super::{swift_dependencies, top_level, MoveInput, MoveOutcome, MoveRefusal};
use crate::identifier_byte::identifier_byte;
use crate::language::Language;
use crate::{lexeme::Lexeme, lexeme_at::lexeme_at, lexeme_line_code::lexeme_line_code};
use std::collections::HashSet;
use std::ops::RangeInclusive;
use ting::{PlaceKind, ReferencesAnswer};

pub(crate) fn check_move_places(
    facts: &MoveInput<'_>, refs: &ReferencesAnswer,
    moved: &[&str], start: usize, words: &HashSet<&str>,
) -> Result<(), MoveRefusal> {
    let refused = |reason| MoveRefusal { outcome: MoveOutcome::Refused, kind: None, reason };
    let source = facts.source;
    let span = u32::try_from(start).unwrap_or(u32::MAX)..=source.end_line;
    if facts.language == "swift" {
        if let Some((name, line)) = inaccessible_binding(facts, &span) {
            return Err(refused(format!("{}:{line}: cannot establish access to {name} in {}", source.file, facts.target)));
        }
        return Ok(());
    }
    if let Some(item) = used_symbol(facts, &span, words) {
        return Err(refused(format!("{}:{}: moved text uses {}", source.file, item.start_line, item.name)));
    }
    if facts.language == "rust" && !visible(moved, source.start_line, start) {
        if let Some(place) = refs.places.iter().find(|p| {
            p.kind != PlaceKind::Definition && p.file != facts.target
                && !(p.file == source.file && span.contains(&p.line))
        }) {
            return Err(refused(format!("{}:{}: move would hide {}", place.file, place.line, source.name)));
        }
    }
    Ok(())
}

fn used_symbol<'a>(
    facts: &'a MoveInput<'_>, span: &RangeInclusive<u32>, words: &HashSet<&str>,
) -> Option<&'a ting::FileSymbol> {
    let source = facts.source;
    facts.symbols[&source.file].iter().find(|item| {
        item.id != source.id && top_level(&source.file, item)
            && !span.contains(&item.start_line) && words.contains(item.name.as_str())
    })
}

fn inaccessible_binding<'a>(facts: &'a MoveInput<'_>, span: &RangeInclusive<u32>) -> Option<(&'a str, u32)> {
    let file = &facts.source.file;
    let tokens = swift_tokens(&facts.contents[file]);
    let first = tokens.partition_point(|(_, line)| line < span.start());
    let end = tokens.partition_point(|(_, line)| line <= span.end());
    let uses = swift_dependencies(&tokens[first..end]);
    let module = facts.modules.get(file).and_then(|m| m.module_path.as_deref());
    let file_use = |name| uses.contains(&(name, None)) || uses.contains(&(name, module));
    let (owner, private) = private_bindings(&tokens, first..end);
    for (name, line, parent, access) in private {
        let required = match parent {
            None => file_use(name),
            Some(_) => uses.iter().any(|&(used, receiver)| used == name && match receiver {
                None | Some("self" | "Self") => parent == owner,
                Some(_) => parent == owner || receiver == parent || access == "fileprivate",
            }),
        };
        if required { return Some((name, line)); }
    }
    facts.symbols.get(file)?.iter().find(|item| {
        !span.contains(&item.start_line) && top_level(file, item) && file_use(&item.name)
    }).map(|item| (item.name.as_str(), item.start_line))
}

type Binding<'a> = (&'a str, u32, Option<&'a str>, &'a str);

fn private_bindings<'a>(
    tokens: &[(&'a str, u32)], moved: std::ops::Range<usize>,
) -> (Option<&'a str>, Vec<Binding<'a>>) {
    let mut bindings = Vec::new();
    let mut scopes = Vec::new();
    let mut body = (None, None);
    let mut owner = None;
    let mut access = None;
    for (i, pair) in tokens.windows(2).enumerate() {
        let (word, (name, at)) = (pair[0].0, pair[1]);
        let (parent, inherited) = scopes.last().copied().unwrap_or_default();
        if i == moved.start { owner = parent; }
        match word {
            "private" | "fileprivate" => access = (name != "(").then_some(word),
            "{" => scopes.push(std::mem::take(&mut body)),
            "}" => { scopes.pop(); }
            "import" | "init" | "subscript" => access = None,
            "extension" => body = (Some(name), access.take()),
            "class" if matches!(name, "func" | "var") => continue,
            "func" | "let" | "var" | "typealias" | "struct" | "enum" | "class" | "actor" | "protocol" => {
                if matches!(word, "struct" | "enum" | "class" | "actor" | "protocol") {
                    if moved.contains(&i) && scopes.is_empty() { owner = Some(name); }
                    body = (Some(name), None);
                }
                if let Some(level) = access.take().or(inherited).filter(|_| !moved.contains(&i)) {
                    bindings.push((name, at, parent, level));
                }
            }
            _ => {}
        }
    }
    (owner, bindings)
}

fn swift_tokens(text: &str) -> Vec<(&str, u32)> {
    let mut tokens = Vec::new();
    let mut line = 1;
    let mut at = 0;
    while at < text.len() {
        let end = match lexeme_at(text.as_bytes(), at, Language::Swift) {
            Ok(Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end))) => end,
            Ok(Some(Lexeme::Literal(end))) => {
                tokens.push(("\"", line));
                interpolations(&text[at..end], line, &mut tokens);
                end
            }
            Ok(None) => {
                let len = text[at..].bytes().take_while(|&b| identifier_byte(b)).count().max(1);
                let word = &text[at..at + len];
                if word != "`" && !word.trim().is_empty() { tokens.push((word, line)); }
                at + len
            }
            Err(_) => text.len(),
        };
        line += u32::try_from(text[at..end].matches('\n').count()).unwrap_or(u32::MAX);
        at = end;
    }
    tokens
}

fn interpolations<'a>(literal: &'a str, line: u32, tokens: &mut Vec<(&'a str, u32)>) {
    for (i, _) in literal.match_indices("\\(") {
        if literal[..i].bytes().rev().take_while(|&b| b == b'\\').count() % 2 != 0 { continue; }
        let mut depth = 0;
        for (word, _) in swift_tokens(&literal[i + 1..]) {
            tokens.push((word, line));
            match word { "(" => depth += 1, ")" => depth -= 1, _ => {} }
            if depth == 0 { break; }
        }
    }
}

fn visible(moved: &[&str], start_line: u32, start: usize) -> bool {
    moved.get(usize::try_from(start_line).unwrap_or(usize::MAX).saturating_sub(start))
        .copied().map(|line| lexeme_line_code(line, Language::Rust).unwrap_or_else(|| line.to_owned()))
        .as_deref().map(crate::after_outer_attributes)
        .is_some_and(|s| s.starts_with("pub ") || s.starts_with("pub(crate)"))
}
