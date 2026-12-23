use crate::move_plan::{HeaderFacts, import_bound_names, relative_import, top_level};
use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;
use ting::ImportLine;

pub(crate) fn header_lines(
    facts: &HeaderFacts<'_>,
    source: &[&str],
    target: &[&str],
    words: &HashSet<&str>,
    moved: RangeInclusive<usize>,
) -> Result<Vec<String>, String> {
    let bindings = target_bindings(facts);
    if let Some((line, _)) = bindings.get(facts.name) {
        return Err(clash(facts.target_file, facts.name, *line));
    }
    let cross = facts.source_crate.filter(|_| facts.source_crate != facts.target_crate);
    let mut headers = Vec::new();
    for import in facts.source_imports {
        let line = usize::try_from(import.line).unwrap_or(0);
        let file = facts.source_file;
        if moved.contains(&line) {
            if relative_import(import) {
                return Err(format!("{file}:{}: relative import", import.line));
            }
            continue;
        }
        if !needed(import, source, line, file, words)? {
            continue;
        }
        let lines = extract(import, source, file, cross)?;
        if already_bound(facts, import, words, &bindings, cross)? {
            continue;
        }
        if !target.windows(lines.len()).any(|window| window == lines) {
            headers.extend(lines);
        }
    }
    Ok(headers)
}

type Bindings<'a> = HashMap<&'a str, (u32, Option<String>)>;

fn clash(target: &str, name: &str, line: u32) -> String {
    format!("{target}:{line}: {name} binds a different item of the same name")
}

fn already_bound(
    facts: &HeaderFacts<'_>,
    import: &ImportLine,
    words: &HashSet<&str>,
    bindings: &Bindings<'_>,
    cross: Option<&str>,
) -> Result<bool, String> {
    let mut present = false;
    let mut missing = false;
    for (name, path) in import_bound_names(import) {
        match bindings.get(name) {
            Some((_, Some(other))) if *other == spell(&path, cross) => present = true,
            Some((line, _)) => return Err(clash(facts.target_file, name, *line)),
            None if words.contains(name) => missing = true,
            None => {}
        }
    }
    if present && missing {
        return Err(format!(
            "{}:{}: a name the target already imports",
            facts.source_file, import.line
        ));
    }
    Ok(present)
}

fn target_bindings<'a>(facts: &HeaderFacts<'a>) -> Bindings<'a> {
    let mut bindings = HashMap::new();
    for import in facts.target_imports {
        for (name, path) in import_bound_names(import) {
            bindings.insert(name, (import.line, Some(path)));
        }
    }
    for symbol in facts.target_symbols {
        if top_level(facts.target_file, symbol) {
            bindings.insert(&symbol.name, (symbol.start_line, None));
        }
    }
    bindings
}

fn spell(path: &str, cross: Option<&str>) -> String {
    match (cross, path.strip_prefix("crate::")) {
        (Some(lib), Some(rest)) => format!("{lib}::{rest}"),
        _ => path.into(),
    }
}

fn needed(
    import: &ImportLine, source: &[&str], line: usize, file: &str, words: &HashSet<&str>,
) -> Result<bool, String> {
    if import.names.iter().any(|name| name == "*") {
        if source.get(line.saturating_sub(1)).is_some_and(|s| !s.starts_with(char::is_whitespace)) {
            return Err(format!("{file}:{}: a glob import the moved text may need", import.line));
        }
        return Ok(false);
    }
    Ok(import_bound_names(import).any(|(name, _)| words.contains(name)))
}

fn use_path(import: &ImportLine) -> Option<&str> {
    import.text.split_once("use ").map(|(_, s)| s.trim_start())
}

fn extract(
    import: &ImportLine,
    source: &[&str],
    file: &str,
    cross: Option<&str>,
) -> Result<Vec<String>, String> {
    let refuse = |why| format!("{file}:{}: {why}", import.line);
    let text = &import.text;
    if relative_import(import) {
        return Err(refuse("relative import"));
    }
    let start = usize::try_from(import.line).ok().and_then(|l| l.checked_sub(1));
    let lines = start.and_then(|i| source.get(i..i + text.lines().count())).filter(|s| !s.is_empty())
        .ok_or_else(|| refuse("invalid import range"))?;
    let mut result: Vec<_> = lines.iter().map(|line| line.to_string()).collect();
    if let Some(lib) = cross.filter(|_| use_path(import).is_some_and(|s| s.starts_with("crate::"))) {
        result[0] = result[0].replacen("crate::", &format!("{lib}::"), 1);
    }
    Ok(result)
}
