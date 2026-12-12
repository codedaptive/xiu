use super::free_identifiers::free_identifiers;
use super::inline_body::InlineBody;
use super::language::Language;
use super::read_body::read_body;
use super::rewrite_inline_file::rewrite_inline_file;
use super::skip_literal::skip_literal;
use super::{InlineRefusal, InlineRefusalKind, InlineRequest, InlineRewrite, InlineVerdict};
use crate::line_of::line_of;

pub fn plan_inline(request: &InlineRequest) -> Result<Vec<InlineRewrite>, InlineRefusal> {
    let language = match request.language.as_str() {
        "rust" => Language::Rust,
        "python" => Language::Python,
        other => return Err(InlineRefusal {
            kind: InlineRefusalKind::UnsupportedLanguage, path: None, line: None,
            reason: format!("not supported for {other} yet"),
        }),
    };
    let refuse = |reason| InlineRefusal {
        kind: InlineRefusalKind::Refused, path: Some(request.definition_path.clone()), line: None, reason,
    };
    let name = &request.name;
    let (body, params) = match &request.verdict {
        InlineVerdict::Refused { reason } => return Err(refuse(format!("Ting refuses to inline `{name}`: {reason}"))),
        InlineVerdict::Inlinable { body, params } => (body, params),
    };
    let body = read_body(body, language)
        .map_err(|f| refuse(format!("the body of `{name}` is not one expression: {f}")))?;
    let (InlineBody::Value(text) | InlineBody::Statement(text)) = &body;
    if let Some(found) = location_macro(text, language) {
        return Err(refuse(format!("the body of `{name}` uses `{found}!`, whose value depends on where it is written")));
    }
    free_identifiers(text, language)
        .map_err(|f| refuse(format!("the body of `{name}` cannot be read safely: {f}")))?;
    if request.delete.is_some() && !request.files.iter().any(|file| file.path == request.definition_path) {
        return Err(refuse(format!("the definition file {} was not given", request.definition_path)));
    }
    if request.delete.is_some() {
        for file in &request.files {
            if let Some(call) = file.calls.iter().filter(|call| !call.verified).min_by_key(|call| call.start_byte) {
                let line = line_of(&file.content, call.start_byte);
                return Err(InlineRefusal {
                    kind: InlineRefusalKind::Refused,
                    path: Some(file.path.clone()),
                    line: Some(line),
                    reason: format!("the call at {} line {line} is unverified, so `{name}` cannot be deleted", file.path),
                });
            }
        }
    }
    request.files.iter().map(|file| {
        let definition = file.path == request.definition_path;
        rewrite_inline_file(file, name, &body, params, language, definition, request.delete.filter(|_| definition))
    }).collect()
}

fn location_macro(text: &str, language: Language) -> Option<&str> {
    if language != Language::Rust {
        return None;
    }
    let names = ["line", "column", "file", "module_path", "include", "include_str", "include_bytes"];
    let mut at = 0;
    while at < text.len() {
        if let Some(end) = skip_literal(text.as_bytes(), at, language).ok()? {
            at = end;
            continue;
        }
        let rest = &text[at..];
        let tail = rest.trim_start_matches(|c: char| c.is_alphanumeric() || c == '_');
        let word = &rest[..rest.len() - tail.len()];
        if word.is_empty() {
            at += rest.chars().next()?.len_utf8();
            continue;
        }
        let after = tail.trim_start();
        if names.contains(&word) && after.starts_with('!') && !after.starts_with("!=") {
            return Some(word);
        }
        at += word.len();
    }
    None
}
