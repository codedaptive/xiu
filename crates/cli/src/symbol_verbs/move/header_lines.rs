use super::{bound_names, move_error, top_level, MoveAnswers};
use crate::answer::{Answer, Outcome};
use std::collections::{HashMap, HashSet};
use ting::ImportLine;

pub(super) fn header_lines(
    a: &MoveAnswers<'_>, source: &[&str], target: &[&str], words: &HashSet<&str>,
) -> Result<Vec<String>, Box<Answer>> {
    let bindings = target_bindings(a);
    if let Some((line, _)) = bindings.get(a.source.name.as_str()) {
        return Err(clash(a.target, &a.source.name, *line));
    }
    let old = &a.modules[&a.source.file].crate_name;
    let cross = old.as_deref().filter(|_| *old != a.modules[a.target].crate_name);
    let mut headers = Vec::new();
    for import in &a.imports[&a.source.file] {
        let file = &a.source.file;
        if import.names.iter().any(|name| name == "*") {
            let index = usize::try_from(import.line).unwrap_or(0).saturating_sub(1);
            if source.get(index).is_some_and(|s| !s.starts_with(char::is_whitespace)) {
                return Err(move_error(Outcome::Refused,
                    format!("{file}:{}: a glob import the moved text may need", import.line)));
            }
            continue;
        }
        if !bound_names(import).any(|(name, _)| words.contains(name)) { continue; }
        let lines = extract(import, source, file, cross)?;
        if already_bound(a, import, words, &bindings, cross)? { continue; }
        if !target.windows(lines.len()).any(|window| window == lines) { headers.extend(lines); }
    }
    Ok(headers)
}

type Bindings<'a> = HashMap<&'a str, (u32, Option<String>)>;

fn clash(target: &str, name: &str, line: u32) -> Box<Answer> {
    move_error(Outcome::Refused, format!("{target}:{line}: {name} binds a different item of the same name"))
}

fn already_bound(
    a: &MoveAnswers<'_>, import: &ImportLine, words: &HashSet<&str>, bindings: &Bindings<'_>, cross: Option<&str>,
) -> Result<bool, Box<Answer>> {
    let mut present = false;
    let mut missing = false;
    for (name, path) in bound_names(import) {
        match bindings.get(name) {
            Some((_, Some(other))) if *other == spell(&path, cross) => present = true,
            Some((line, _)) => return Err(clash(a.target, name, *line)),
            None if words.contains(name) => missing = true,
            None => {}
        }
    }
    if present && missing {
        return Err(move_error(Outcome::Refused, format!("{}:{}: a name the target already imports",
            a.source.file, import.line)));
    }
    Ok(present)
}

fn target_bindings<'a>(a: &'a MoveAnswers<'_>) -> Bindings<'a> {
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
