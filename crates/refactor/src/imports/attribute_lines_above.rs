use super::ImportRefusal;
use crate::attribute_line::AttributeLine;
use crate::language::Language;
use crate::lexeme_line_code::lexeme_line_code;
use crate::outer_attribute_line::outer_attribute_line;

pub(crate) fn attribute_lines_above(line: usize, file_lines: &[&str]) -> Result<Vec<usize>, ImportRefusal> {
    let refuse = |form| Err(ImportRefusal::UnsafeForm { line, form });
    let mut codes = (1..line.min(file_lines.len() + 1)).rev()
        .map(|at| (at, lexeme_line_code(file_lines[at - 1], Language::Rust)));
    let mut above = Vec::new();
    let mut past_run = None;
    for (at, code) in codes.by_ref() {
        match code.as_deref().map(|s| (outer_attribute_line(s), s)) {
            Some((AttributeLine::Whole, _)) => above.push(at),
            Some((AttributeLine::Parted, s)) => {
                if s.starts_with("#[") && crate::after_outer_attributes(s).starts_with(']') {
                    return refuse("a stray closing bracket");
                }
                return refuse("an attribute over several lines");
            }
            _ => {
                past_run = Some(code);
                break;
            }
        }
    }
    if let Some(form) = past_gap_refusal(past_run.into_iter().chain(codes.map(|(_, code)| code))) {
        return refuse(form);
    }
    above.reverse();
    Ok(above)
}

fn past_gap_refusal(mut codes: impl Iterator<Item = Option<String>>) -> Option<&'static str> {
    match codes.find(|code| code.as_deref() != Some(""))? {
        None => Some("a block comment over several lines above a use"),
        Some(code) if outer_attribute_line(&code) != AttributeLine::Other => Some("an attribute separated from its use"),
        Some(_) => None,
    }
}
