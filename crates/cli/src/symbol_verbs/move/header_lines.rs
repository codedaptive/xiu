use super::{bound_names, move_error, top_level, MoveAnswers};
use crate::answer::{Answer, Outcome};
use std::collections::{HashMap, HashSet};
use ting::ImportLine;

pub(super) fn header_lines(
    a: &MoveAnswers<'_>, source: &[&str], target: &[&str], words: &HashSet<&str>,
) -> Result<Vec<String>, Box<Answer>> {
    let bindings = target_bindings(a);
    let clash = |name: &str, line| move_error(Outcome::Refused,
        format!("{}:{line}: {name} binds a different item of the same name", a.target));
    if let Some((line, _)) = bindings.get(a.source.name.as_str()) {
        return Err(clash(&a.source.name, *line));
    }
    let old = &a.modules[&a.source.file].crate_name;
    let cross = old.as_deref().filter(|_| *old != a.modules[a.target].crate_name);
    let mut headers = Vec::new();
    for import in &a.imports[&a.source.file] {
        if !bound_names(import).any(|(name, _)| words.contains(name)) { continue; }
        let lines = extract(import, source, &a.source.file, cross)?;
        for (bound, path) in bound_names(import) {
            if let Some((line, Some(other))) = bindings.get(bound) {
                if *other == spell(&path, cross) { continue; }
                return Err(clash(bound, *line));
            }
            if let Some((line, None)) = bindings.get(bound) { return Err(clash(bound, *line)); }
        }
        if !target.windows(lines.len()).any(|window| window == lines) { headers.extend(lines); }
    }
    Ok(headers)
}

fn target_bindings<'a>(a: &'a MoveAnswers<'_>) -> HashMap<&'a str, (u32, Option<String>)> {
    let mut bindings = HashMap::new();
    for import in a.imports.get(a.target).into_iter().flatten() {
        for (name, path) in bound_names(import) {
            bindings.insert(name, (import.line, Some(path)));
        }
    }
    for symbol in a.symbols.get(a.target).into_iter().flatten() {
        if top_level(a.target, symbol) { bindings.insert(&symbol.name, (symbol.start_line, None)); }
    }
    bindings
}

fn spell(path: &str, cross: Option<&str>) -> String {
    match (cross, path.strip_prefix("crate::")) {
        (Some(lib), Some(rest)) => format!("{lib}::{rest}"),
        _ => path.into(),
    }
}

fn extract(import: &ImportLine, source: &[&str], file: &str, cross: Option<&str>) -> Result<Vec<String>, Box<Answer>> {
    let refuse = |why| move_error(Outcome::Refused, format!("{file}:{}: {why}", import.line));
    let text = &import.text;
    let path = text.split_once("use ").map(|(_, s)| s.trim_start());
    if text.contains("super::") || text.contains("self::") || text.starts_with("from .")
        || path.is_some_and(|s| s.starts_with("::")) {
        return Err(refuse("relative import"));
    }
    let start = usize::try_from(import.line).ok().and_then(|l| l.checked_sub(1));
    let lines = start.and_then(|i| source.get(i..i + text.lines().count())).filter(|s| !s.is_empty())
        .ok_or_else(|| refuse("invalid import range"))?;
    let mut result: Vec<_> = lines.iter().map(|line| line.to_string()).collect();
    if let Some(lib) = cross.filter(|_| path.is_some_and(|s| s.starts_with("crate::"))) {
        result[0] = result[0].replacen("crate::", &format!("{lib}::"), 1);
    }
    Ok(result)
}
