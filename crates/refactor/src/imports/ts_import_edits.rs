use super::import_line_number::import_line_number;
use super::import_text_at::import_text_at;
use super::sort_edits::sort_edits;
use super::{ts_config, ts_specifier, TsImportError, TsOptions, TsPolicy};
use crate::has_whole_name::has_whole_name;
use crate::ImportEdit::{self, InsertAfter, Replace};
use crate::MoveInput;
use std::collections::BTreeSet;
use ting::ImportLine;

pub(crate) fn ts_import_edits(
    input: &MoveInput<'_>, path: &str, options: &TsOptions<'_>,
) -> Result<Vec<ImportEdit>, TsImportError> {
    let mode = ts_config(path, options)?;
    let lines: Vec<_> = input.contents.get(path).ok_or("missing importer")?.lines().collect();
    let imports = input.imports.get(path).ok_or("missing imports")?.iter()
        .map(|import| import_text_at(import, &lines).map_err(|error| error.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let item = &input.source.name;
    let moved: BTreeSet<_> = imports.iter().filter(|import| {
        import.names.iter().any(|name| has_whole_name(name.as_bytes(), item, true))
    }).map(|import| import.line).collect();
    let new = ts_specifier(input, path, &mode, &moved)?;
    if path == input.source.file {
        if !moved.is_empty() { return Err(format!("conflicting import of {item}").into()); }
        return insert(input, &imports, &lines, &new, options);
    }
    if moved.is_empty() { return Err(format!("no named import of {item}").into()); }
    let mut edits = Vec::new();
    for import in imports.iter().filter(|import| moved.contains(&import.line)) {
        let changes = rewrite(import, item, &new, options).map_err(|TsImportError { policy, reason }| {
            TsImportError { policy, reason: format!("line {}: {reason}", import.line) }
        })?;
        edits.extend(changes);
    }
    sort_edits(&mut edits);
    Ok(edits)
}

fn insert(
    input: &MoveInput<'_>, imports: &[ImportLine], lines: &[&str], new: &str, options: &TsOptions<'_>,
) -> Result<Vec<ImportEdit>, TsImportError> {
    let kind = match input.source.kind.as_str() {
        "interface" | "type" | "type_alias" if !options.allow_type_imports => return Err(TsPolicy::TypeImport.into()),
        "interface" | "type" | "type_alias" => "import type",
        _ => "import",
    };
    let line = imports.iter().filter(|i| i.text.trim_start().starts_with("import"))
        .map(|i| import_line_number(i) + i.text.matches('\n').count()).max()
        .unwrap_or_else(|| lines.iter().take_while(|line| {
            line.starts_with("#!") || line.trim_start().starts_with("//")
                || line.trim_start().starts_with(['\'', '"'])
        }).count());
    Ok(vec![InsertAfter { line, text: format!("{kind} {{ {} }} from '{new}';", input.source.name) }])
}

fn rewrite(
    import: &ImportLine, item: &str, new: &str, options: &TsOptions<'_>,
) -> Result<Vec<ImportEdit>, TsImportError> {
    let (head, rest) = import.text.split_once('{').ok_or("expected named bindings")?;
    let (body, tail) = rest.split_once('}').ok_or("missing closing brace")?;
    let spec = tail.trim_start().strip_prefix("from").ok_or("missing from")?.trim_start();
    let (quote, after) = literal(spec, import.from.as_deref())?;
    let mut names: Vec<_> = body.trim().strip_suffix(',').unwrap_or(body).split(',').map(str::trim).collect();
    let pos = binding(head, &names, item, options)?;
    let line = import_line_number(import);
    if names.len() == 1 {
        let before = &import.text[..import.text.len() - spec.len()];
        let line = line + before.matches('\n').count();
        let prefix = before.rsplit('\n').next().unwrap_or_default();
        return Ok(vec![Replace { line, text: format!("{prefix}{quote}{new}{quote}{after}") }]);
    }
    if import.text.contains('\n') { return Err("multiline mixed import".into()); }
    let moved = names.remove(pos);
    let end = if after.trim_start().starts_with(';') { ";" } else { "" };
    Ok(vec![
        Replace { line, text: format!("{head}{{ {} }}{tail}", names.join(", ")) },
        InsertAfter { line, text: format!("{head}{{ {moved} }} from {quote}{new}{quote}{end}") },
    ])
}

fn literal<'a>(spec: &'a str, expected: Option<&str>) -> Result<(char, &'a str), &'static str> {
    let quote = spec.chars().next().filter(|q| matches!(q, '\'' | '"')).ok_or("unquoted specifier")?;
    let (from, after) = spec[1..].split_once(quote).ok_or("unterminated specifier")?;
    let extra = after.trim_start().strip_prefix(';').unwrap_or(after).trim_start();
    if Some(from) != expected || after.contains('\n') || !(extra.is_empty() || extra.starts_with("//")) {
        return Err("ambiguous import statement");
    }
    Ok((quote, after))
}

fn parse(name: &str) -> Result<(&str, Option<&str>, bool), &'static str> {
    if name.contains(['/', '\'', '"']) { return Err("unsupported binding syntax"); }
    let words: Vec<_> = name.split_whitespace().collect();
    match words.as_slice() {
        [name] => Ok((*name, None, false)),
        [name, "as", local] => Ok((*name, Some(*local), false)),
        ["type", name] => Ok((*name, None, true)),
        ["type", name, "as", local] => Ok((*name, Some(*local), true)),
        _ => Err("unsupported named binding"),
    }
}

fn binding(
    head: &str, names: &[&str], item: &str, options: &TsOptions<'_>,
) -> Result<usize, TsImportError> {
    let mut found = None;
    for (pos, name) in names.iter().enumerate() {
        let (original, alias, inline_type) = parse(name)?;
        if original != item {
            if alias == Some(item) { return Err("conflicting alias".into()); }
            continue;
        }
        if found.replace(pos).is_some() { return Err("ambiguous named binding".into()); }
        check_policy(head, alias.is_some(), inline_type, options)?;
    }
    Ok(found.ok_or("no matching binding")?)
}

fn check_policy(
    head: &str, alias: bool, inline_type: bool, options: &TsOptions<'_>,
) -> Result<(), TsImportError> {
    let words: Vec<_> = head.split_whitespace().collect();
    let typed = match words.as_slice() {
        ["import" | "export"] => inline_type,
        ["import" | "export", "type"] => true,
        _ => return Err("unsupported import form".into()),
    };
    if words[0] == "export" && !options.allow_reexports { return Err(TsPolicy::ReExport.into()); }
    if alias && !options.allow_aliases { return Err(TsPolicy::Alias.into()); }
    if typed && !options.allow_type_imports { return Err(TsPolicy::TypeImport.into()); }
    Ok(())
}
