use super::import_line_number::import_line_number;
use super::import_text_at::import_text_at;
use super::sort_edits::sort_edits;
use super::{ImportEdit, ImportRefusal, ModulePath};
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use ting::ImportLine;

pub(crate) fn swift_import_edits(
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    file_lines: &[&str],
    in_destination: bool,
    verified_use: bool,
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    let (old, new) = (old_module.0.as_str(), new_module.0.as_str());
    if old == new {
        return Ok(Vec::new());
    }
    let mut scoped_old = Vec::new();
    let mut last = 0;
    let (mut whole_new, mut scoped_new) = (false, false);
    for import in imports {
        let import = import_text_at(import, file_lines)?;
        last = last.max(import_line_number(&import) + import.text.matches('\n').count());
        match (import.from.as_deref(), import.names.as_slice()) {
            (None, [name]) => whole_new |= name == new,
            (Some(module), [name]) if name == item && module == old => scoped_old.push(import),
            (Some(module), [name]) if name == item => scoped_new |= module == new,
            _ => {}
        }
    }
    let mut edits = Vec::new();
    for import in &scoped_old {
        edits.extend(follow_scoped_import(import, old, new, item, in_destination || scoped_new)?);
    }
    if verified_use && !in_destination && !whole_new && !scoped_new && scoped_old.is_empty() {
        edits.push(ImportEdit::InsertAfter { line: last, text: format!("import {new}") });
    }
    sort_edits(&mut edits);
    Ok(edits)
}

fn follow_scoped_import(
    import: &ImportLine,
    old: &str,
    new: &str,
    item: &str,
    obsolete: bool,
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    let line = import_line_number(import);
    let refuse = |form: &'static str| ImportRefusal::UnsafeForm { line, form };
    let (path, end) = scoped_path(&import.text, old, item)
        .ok_or(refuse("a Swift import that does not match its path"))?;
    if obsolete {
        let after = trivia_end(end).map(|rest| rest.strip_prefix(';').unwrap_or(rest));
        if after.and_then(trivia_end) != Some("") {
            return Err(refuse("a Swift import sharing its line with other code"));
        }
        let last = line + import.text.matches('\n').count();
        return Ok((line..=last).map(|line| ImportEdit::Delete { line }).collect());
    }
    let before = &import.text[..import.text.len() - path.len()];
    let prefix = before.rsplit('\n').next().unwrap_or(before);
    let tail = &path[old.len()..];
    let suffix = tail.split('\n').next().unwrap_or(tail);
    Ok(vec![ImportEdit::Replace {
        line: line + before.matches('\n').count(),
        text: format!("{prefix}{new}{suffix}"),
    }])
}

fn scoped_path<'a>(text: &'a str, old: &str, item: &str) -> Option<(&'a str, &'a str)> {
    let code = trivia_end(crate::after_swift_attributes(text))?;
    let (keyword, rest) = word(code)?;
    let rest = match keyword {
        "import" => rest,
        "private" | "fileprivate" | "internal" | "package" | "public" => {
            let (keyword, rest) = word(rest)?;
            (keyword == "import").then_some(rest)?
        }
        _ => return None,
    };
    let path = word(rest)?.1;
    let member = trivia_end(path.strip_prefix(old)?)?.strip_prefix('.')?;
    let end = trivia_end(member)?.strip_prefix(item)?;
    (end.is_empty() || end.starts_with([';', '/']) || end.starts_with(char::is_whitespace))
        .then_some((path, end))
}

fn word(text: &str) -> Option<(&str, &str)> {
    let end = text.find(|c: char| c.is_whitespace() || c == '/')?;
    Some((&text[..end], trivia_end(&text[end..])?))
}

fn trivia_end(text: &str) -> Option<&str> {
    let mut rest = text.trim_start();
    loop {
        match lexeme_at(rest.as_bytes(), 0, Language::Swift).ok()? {
            Some(Lexeme::BlockComment(end) | Lexeme::LineComment(end)) => rest = rest[end..].trim_start(),
            _ => return Some(rest),
        }
    }
}
