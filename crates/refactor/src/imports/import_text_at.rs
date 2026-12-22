use super::import_line_number::import_line_number;
use super::ImportRefusal;
use ting::ImportLine;

pub(crate) fn import_text_at(import: &ImportLine, file_lines: &[&str]) -> Result<ImportLine, ImportRefusal> {
    let line = import_line_number(import);
    let refuse = ImportRefusal::UnsafeForm {
        line,
        form: "an import that does not match the file",
    };
    let last = line + import.text.matches('\n').count();
    let start = line.checked_sub(1);
    let lines = start.and_then(|start| file_lines.get(start..last)).ok_or(refuse.clone())?;
    let lines: Vec<&str> = lines.iter().map(|line| line.strip_suffix('\r').unwrap_or(line)).collect();
    let ting_first = import.text.split('\n').next().unwrap_or_default().trim();
    if lines[0].trim_start().starts_with("#[") {
        return Err(ImportRefusal::UnsafeForm { line, form: "an attributed use" });
    }
    if !lines[0].trim_start().starts_with(ting_first) {
        return Err(refuse);
    }
    Ok(ImportLine {
        text: lines.join("\n"),
        ..import.clone()
    })
}
