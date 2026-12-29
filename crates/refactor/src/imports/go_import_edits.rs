use super::import_line_number::import_line_number;
use super::sort_edits::sort_edits;
use super::{ImportEdit, ImportRefusal, ModulePath};
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use ting::ImportLine;

pub(super) fn go_import_edits(
    old_module: &ModulePath,
    new_module: &ModulePath,
    imports: &[ImportLine],
    file_lines: &[&str],
) -> Result<Vec<ImportEdit>, ImportRefusal> {
    if old_module == new_module {
        return Ok(Vec::new());
    }
    let (old, new) = (old_module.0.as_str(), new_module.0.as_str());
    let news: Vec<&ImportLine> = imports.iter().filter(|import| import.from.as_deref() == Some(new)).collect();
    let mut edits = (imports.iter().filter(|import| import.from.as_deref() == Some(old)))
        .map(|import| {
            let imported = news.iter().any(|other| other.names.first() == import.names.first());
            old_import_edit(import, [old, new], imported, file_lines)
        })
        .collect::<Result<Vec<_>, _>>()?;
    if edits.is_empty() && news.iter().all(|import| import.names.first().is_some_and(|alias| alias == "_")) {
        let line = package_line(file_lines)
            .ok_or(ImportRefusal::UnsafeMove { form: "a Go file with no package clause" })?;
        edits.push(ImportEdit::InsertAfter { line, text: format!("import \"{new}\"") });
    }
    sort_edits(&mut edits);
    Ok(edits)
}

fn old_import_edit(
    import: &ImportLine,
    [old, new]: [&str; 2],
    imported: bool,
    file_lines: &[&str],
) -> Result<ImportEdit, ImportRefusal> {
    let first = import_line_number(import);
    let quoted = format!("\"{old}\"");
    let (line, before, after) = (file_lines.iter().enumerate())
        .skip(first.saturating_sub(1))
        .take(import.text.matches('\n').count() + 1)
        .filter(|(_, text)| !text.trim_start().starts_with("//"))
        .find_map(|(at, text)| {
            let (before, after) = text.trim_end_matches('\r').split_once(&quoted)?;
            Some((at + 1, before, after))
        })
        .ok_or(ImportRefusal::UnsafeForm { line: first, form: "an import that does not match the file" })?;
    if !imported {
        return Ok(ImportEdit::Replace { line, text: format!("{before}\"{new}\"{after}") });
    }
    let alias = import.names.first().map(String::as_str);
    let alone = before.split_whitespace().all(|word| word == "import" || Some(word) == alias)
        && (after.trim().is_empty() || after.trim_start().starts_with("//"));
    if !alone {
        return Err(ImportRefusal::UnsafeForm { line, form: "an import line shared with other code" });
    }
    Ok(ImportEdit::Delete { line })
}

fn package_line(file_lines: &[&str]) -> Option<usize> {
    let text = file_lines.join("\n");
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        match lexeme_at(bytes, at, Language::Go) {
            Ok(Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end))) => at = end,
            Ok(None) if bytes[at].is_ascii_whitespace() => at += 1,
            _ => break,
        }
    }
    bytes[at..].starts_with(b"package").then(|| bytes[..at].iter().filter(|&&byte| byte == b'\n').count() + 1)
}
