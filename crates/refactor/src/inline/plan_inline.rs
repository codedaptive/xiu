use ting::{InlineParam, InlineVerdict, RefusalReason};
use super::form::Form;
use super::inline_language::InlineLanguage;
use super::body_forms::body_forms;
use super::body_refusal::body_refusal;
use super::free_identifiers::free_identifiers;
use super::inline_body::InlineBody;
use super::place_dependent_name::place_dependent_name;
use super::read_inline_body::read_inline_body;
use super::refusal_reason_text::refusal_reason_text;
use super::rewrite_inline_file::rewrite_inline_file;
use super::side_effects_reason::side_effects_reason;
use super::unverified_delete_refusal::unverified_delete_refusal;
use super::{InlineRefusal, InlineRefusalKind, InlineRequest, InlineRewrite};
use crate::line_of::line_of;

fn side_effect_refusal(request: &InlineRequest, reason: &RefusalReason) -> Option<InlineRefusal> {
    if *reason != RefusalReason::SideEffectArg {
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

fn checked_body(
    request: &InlineRequest, body: &str, params: &[InlineParam], language: InlineLanguage,
) -> Result<InlineBody, String> {
    let name = &request.name;
    let check_place = |text: &str, forms: &[Form]| {
        if let Some(found) = place_dependent_name(text, params, forms, language) {
            return Err(format!("the body of `{name}` uses `{found}`, whose value depends on where it is written"));
        }
        Ok(())
    };
    let check_await_first = matches!(language, InlineLanguage::Swift | InlineLanguage::TypeScript);
    if check_await_first {
        check_place(body, &[])?;
    }
    let body = read_inline_body(&request.definition_source, body, language).map_err(|e| body_refusal(name, e))?;
    let (InlineBody::Value(text) | InlineBody::Statement(text)) = &body;
    let unreadable = |f: String| format!("the body of `{name}` cannot be read safely: {f}");
    let forms = body_forms(text, language).map_err(unreadable)?;
    if !check_await_first {
        check_place(text, &forms)?;
    }
    free_identifiers(text, language).map_err(unreadable)?;
    Ok(body)
}

pub fn plan_inline(request: &InlineRequest) -> Result<Vec<InlineRewrite>, InlineRefusal> {
    let Some(language) = InlineLanguage::named(&request.language) else {
        return Err(InlineRefusal {
            kind: InlineRefusalKind::UnsupportedLanguage, path: None, line: None,
            reason: format!("not supported for {} yet", request.language),
        });
    };
    let refuse = |reason| InlineRefusal {
        kind: InlineRefusalKind::Refused, path: Some(request.definition_path.clone()), line: None, reason,
    };
    let name = &request.name;
    let (body, params) = match &request.verdict {
        InlineVerdict::Refused { reason } => return Err(side_effect_refusal(request, reason)
            .unwrap_or_else(|| refuse(format!("Ting refuses to inline `{name}`: {}", refusal_reason_text(reason))))),
        InlineVerdict::Inlinable { body, params } => (body, params),
    };
    let body = checked_body(request, body, params, language).map_err(refuse)?;
    if request.delete.is_some() && !request.files.iter().any(|file| file.path == request.definition_path) {
        return Err(refuse(format!("the definition file {} was not given", request.definition_path)));
    }
    if let Some(refusal) = unverified_delete_refusal(request) {
        return Err(refusal);
    }
    request.files.iter().map(|file| {
        let definition = file.path == request.definition_path;
        rewrite_inline_file(file, request, &body, params, language, definition, request.delete.filter(|_| definition))
    }).collect()
}
