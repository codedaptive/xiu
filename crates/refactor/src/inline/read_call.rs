use super::call_text::CallText;
use super::language::Language;
use super::scan_args::scan_args;
use super::CallPlace;
use crate::matches_whole_name::matches_whole_name;

pub(super) fn read_call(
    content: &[u8],
    call: CallPlace,
    name: &str,
    language: Language,
) -> Result<CallText, String> {
    if !matches_whole_name(content, call.start_byte, call.end_byte, name) {
        return Err(format!("is not `{name}`"));
    }
    if previous(&content[..call.start_byte]) == Some(b'.') {
        return Err("is a method call, which is not supported yet".into());
    }
    let start = match language {
        Language::Rust => path_start(&content[..call.start_byte]),
        Language::Python => call.start_byte,
    };
    let open = next(content, call.end_byte);
    if content.get(open) != Some(&b'(') {
        return Err(format!("is not a call of `{name}`"));
    }
    let (end, args) = scan_args(content, open, name, language)?;
    let after = content.get(next(content, end));
    let before = &content[..start];
    let statement = match language {
        Language::Rust => after == Some(&b';') && matches!(before.trim_ascii_end().last(), None | Some(b'{' | b'}' | b';')),
        Language::Python => matches!(after, None | Some(b'\n' | b'\r')) && matches!(previous(before), None | Some(b'\n')),
    };
    Ok(CallText { start, end, args, statement })
}

fn previous(bytes: &[u8]) -> Option<u8> {
    bytes.iter().rev().copied().find(|b| !matches!(b, b' ' | b'\t'))
}

fn next(bytes: &[u8], at: usize) -> usize {
    at + bytes[at..].iter().take_while(|b| matches!(b, b' ' | b'\t')).count()
}

fn path_start(mut prefix: &[u8]) -> usize {
    while let Some(left) = prefix.strip_suffix(b"::") {
        let len = left.iter().rev().take_while(|b| b.is_ascii_alphanumeric() || **b == b'_' || **b >= 128).count();
        let start = left.len() - len;
        if len == 0 || left[start].is_ascii_digit() {
            break;
        }
        prefix = &left[..start];
    }
    prefix.len()
}
