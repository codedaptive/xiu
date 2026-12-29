use super::swift_distinct_binding::swift_distinct_binding;
use super::{swift_dependencies, swift_tokens, top_level, MoveInput, MoveOutcome, MoveRefusal};
use crate::language::Language;
use crate::lexeme_line_code::lexeme_line_code;
use std::collections::HashSet;
use std::ops::RangeInclusive;
use ting::{PlaceKind, ReferencesAnswer};

pub(crate) fn check_move_places(
    facts: &MoveInput<'_>, refs: &ReferencesAnswer,
    moved: &[&str], start: usize, words: &HashSet<&str>, dependencies: &[ReferencesAnswer],
) -> Result<(), MoveRefusal> {
    let refused = |reason| MoveRefusal { outcome: MoveOutcome::Refused, kind: None, policy: None, reason };
    let source = facts.source;
    let span = u32::try_from(start).unwrap_or(u32::MAX)..=source.end_line;
    if facts.language == "swift" {
        if let Some((name, line)) = inaccessible_binding(facts, &span, dependencies) {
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

fn inaccessible_binding<'a>(
    facts: &'a MoveInput<'_>, span: &RangeInclusive<u32>, dependencies: &[ReferencesAnswer],
) -> Option<(&'a str, u32)> {
    let file = &facts.source.file;
    let tokens = swift_tokens(&facts.contents[file]);
    let first = tokens.partition_point(|(_, line)| line < span.start());
    let end = tokens.partition_point(|(_, line)| line <= span.end());
    let uses = swift_dependencies(&tokens[first..end]);
    let module = facts.modules.get(file).and_then(|m| m.module_path.as_deref());
    let file_use = |name| uses.contains(&(name, None)) || uses.contains(&(name, module));
    let (owner, private) = private_bindings(&tokens, first..end);
    for (name, line, parent) in private {
        let required = match parent {
            None => file_use(name),
            Some(_) => uses.iter().any(|&(used, receiver)| {
                used == name && (parent == owner || !matches!(receiver, None | Some("self" | "Self")))
                    && !swift_distinct_binding(facts, dependencies, used, name)
            }),
        };
        if required { return Some((name, line)); }
    }
    facts.symbols.get(file)?.iter().find(|item| {
        !span.contains(&item.start_line) && top_level(file, item) && file_use(&item.name)
    }).map(|item| (item.name.as_str(), item.start_line))
}

type Binding<'a> = (&'a str, u32, Option<&'a str>);
type Scope<'a> = (Option<&'a str>, bool);

fn private_bindings<'a>(
    tokens: &[(&'a str, u32)], moved: std::ops::Range<usize>,
) -> (Option<&'a str>, Vec<Binding<'a>>) {
    let mut bindings = Vec::new();
    let mut scopes: Vec<Scope<'a>> = Vec::new();
    let mut body = (None, false);
    let mut owner = None;
    let mut restricted = false;
    for (i, pair) in tokens.windows(2).enumerate() {
        let (word, (name, at)) = (pair[0].0, pair[1]);
        let (parent, inherited) = scopes.last().copied().unwrap_or_default();
        if i == moved.start { owner = parent; }
        match (word, name) {
            ("class", "func" | "var") => continue,
            ("struct" | "enum" | "class" | "actor" | "protocol", _) => {
                if moved.contains(&i) && scopes.is_empty() { owner = Some(name); }
                body = (Some(name), false);
            }
            ("func" | "let" | "var" | "typealias", _) => {}
            _ => { update_scope(word, name, &mut scopes, &mut body, &mut restricted); continue; }
        }
        let private = (std::mem::take(&mut restricted) || inherited) && !moved.contains(&i);
        bindings.extend(private.then_some((name, at, parent)));
    }
    (owner, bindings)
}

fn update_scope<'a>(
    word: &str, name: &'a str, scopes: &mut Vec<Scope<'a>>, body: &mut Scope<'a>, restricted: &mut bool,
) {
    match word {
        "private" | "fileprivate" => *restricted = name != "(",
        "{" => scopes.push(std::mem::take(body)),
        "}" => { scopes.pop(); }
        "import" | "init" | "subscript" => *restricted = false,
        "extension" => *body = (Some(name), std::mem::take(restricted)),
        _ => {}
    }
}

fn visible(moved: &[&str], start_line: u32, start: usize) -> bool {
    moved.get(usize::try_from(start_line).unwrap_or(usize::MAX).saturating_sub(start))
        .copied().map(|line| lexeme_line_code(line, Language::Rust).unwrap_or_else(|| line.to_owned()))
        .as_deref().map(crate::after_outer_attributes)
        .is_some_and(|s| s.starts_with("pub ") || s.starts_with("pub(crate)"))
}
