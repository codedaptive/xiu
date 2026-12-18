use crate::language::Language;
use super::free_identifiers::free_identifiers;
use super::inline_body::InlineBody;
use super::place_dependent_name::place_dependent_name;
use super::read_body::read_body;
use super::rewrite_inline_file::rewrite_inline_file;
use super::side_effects_reason::side_effects_reason;
use super::source_statement::source_statement;
use super::{InlineRefusal, InlineRefusalKind, InlineRefusalReason, InlineRequest, InlineRewrite, InlineVerdict};
use crate::line_of::line_of;

fn side_effect_refusal(request: &InlineRequest, reason: &InlineRefusalReason) -> Option<InlineRefusal> {
    if *reason != InlineRefusalReason::SideEffectArg {
        return None;
    }
    request.files.iter().find_map(|file| {
        let call = file.calls.iter().filter(|call| call.side_effects).min_by_key(|call| call.start_byte)?;
        let line = line_of(&file.content, call.start_byte);
        Some(InlineRefusal {
            kind: InlineRefusalKind::Refused,
            path: Some(file.path.clone()),
            line: Some(line),
            reason: side_effects_reason(&format!("{} line {line}", file.path)),
        })
    })
}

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
        InlineVerdict::Refused { reason } => return Err(side_effect_refusal(request, reason)
            .unwrap_or_else(|| refuse(format!("Ting refuses to inline `{name}`: {reason}")))),
        InlineVerdict::Inlinable { body, params } => (body, params),
    };
    let unreadable = |f: String| refuse(format!("the body of `{name}` is not one expression: {f}"));
    let body = if request.definition_source.is_empty() {
        read_body(body, language).map_err(unreadable)?
    } else {
        let statement = source_statement(&request.definition_source, language).map_err(unreadable)?;
        let (InlineBody::Value(text) | InlineBody::Statement(text)) = read_body(body, language).map_err(unreadable)?;
        if statement { InlineBody::Statement(text) } else { InlineBody::Value(text) }
    };
    let (InlineBody::Value(text) | InlineBody::Statement(text)) = &body;
    if let Some(found) = place_dependent_name(text, params, language) {
        return Err(refuse(format!("the body of `{name}` uses `{found}`, whose value depends on where it is written")));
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
