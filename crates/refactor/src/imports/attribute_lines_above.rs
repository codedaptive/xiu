use super::ImportRefusal;
use crate::after_outer_attributes;
use crate::rust_line_code::rust_line_code;

pub(crate) fn attribute_lines_above(line: usize, file_lines: &[&str]) -> Result<Vec<usize>, ImportRefusal> {
    let refuse = |form| Err(ImportRefusal::UnsafeForm { line, form });
    let mut codes = (1..line.min(file_lines.len() + 1)).rev().map(|at| (at, rust_line_code(file_lines[at - 1])));
    let mut above = Vec::new();
    let mut past_run = None;
    for (at, code) in codes.by_ref() {
        match code {
            Some(code) if outer_attribute(&code) => above.push(at),
            Some(code) if attribute_tail(&code) => return refuse("an attribute over several lines"),
            code => {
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
        Some(code) if outer_attribute(&code) || attribute_tail(&code) => Some("an attribute separated from its use"),
        Some(_) => None,
    }
}

fn outer_attribute(code: &str) -> bool {
    code.starts_with("#[") && after_outer_attributes(code).is_empty()
}

fn attribute_tail(code: &str) -> bool {
    code.ends_with(']') && !code.starts_with("#[") && !code.starts_with("#![")
}
