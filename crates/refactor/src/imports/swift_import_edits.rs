use super::import_line_number::import_line_number;
use super::import_text_at::import_text_at;
use super::sort_edits::sort_edits;
use super::{ImportEdit, ImportRefusal, ModulePath};
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use ting::ImportLine;

pub(super) fn swift_import_edits(
    item: &str,
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    file_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    let (old, new) = (old_module.0.as_str(), new_module.0.as_str());
    if old == new {
        return Ok(Vec::new());
    }
    let mut edits = Vec::new();
    let mut last = 0;
    let mut imported = false;
    for import in imports {
        let import = import_text_at(import, file_lines)?;
        let line = import_line_number(&import);
        last = last.max(line + import.text.matches('\n').count());
        let module = match (import.from.as_deref(), import.names.as_slice()) {
            (None, [name]) => name.as_str(),
            (Some(module), [name]) if name == item => module,
            _ => continue,
        };
        if module == new {
            imported = true;
        } else if module == old {
            edits.push(replace_module(&import, old, new, item).ok_or(ImportRefusal::UnsafeForm {
                line,
                form: "a Swift import that does not match its path",
            })?);
        }
    }
    if edits.is_empty() && !imported {
        edits.push(ImportEdit::InsertAfter { line: last, text: format!("import {new}") });
    }
    sort_edits(&mut edits);
    Ok(edits)
}

fn replace_module(import: &ImportLine, old: &str, new: &str, item: &str) -> Option<ImportEdit> {
    let code = trivia_end(crate::after_swift_attributes(&import.text))?;
    let (keyword, rest) = word(code)?;
    let rest = match keyword {
        "import" => rest,
        "private" | "fileprivate" | "internal" | "package" | "public" => {
            let (keyword, rest) = word(rest)?;
            (keyword == "import").then_some(rest)?
        }
        _ => return None,
    };
    let path = if import.from.is_some() { word(rest)?.1 } else { rest };
    let tail = path.strip_prefix(old)?;
    let end = if import.from.is_some() {
        trivia_end(trivia_end(tail)?.strip_prefix('.')?)?.strip_prefix(item)?
    } else {
        tail
    };
    if !end.is_empty() && !end.starts_with([';', '/']) && !end.starts_with(char::is_whitespace) {
        return None;
    }
    let before = &import.text[..import.text.len() - path.len()];
    let prefix = before.rsplit('\n').next()?;
    let suffix = tail.split('\n').next()?;
    Some(ImportEdit::Replace {
        line: import_line_number(import) + before.matches('\n').count(),
        text: format!("{prefix}{new}{suffix}"),
    })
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
