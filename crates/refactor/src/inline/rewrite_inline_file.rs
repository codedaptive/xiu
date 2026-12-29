use super::inline_language::InlineLanguage;
use super::bind_args::bind_args;
use super::body_forms::body_forms;
use super::bound_names::bound_names;
use super::call_text::CallText;
use super::check_bindings::check_bindings;
use super::check_names::check_names;
use super::form::Form;
use super::inline_body::InlineBody;
use super::is_atomic::is_atomic;
use super::match_line_endings::match_line_endings;
use super::method_receiver::method_receiver;
use super::read_call::read_call;
use super::side_effects_reason::side_effects_reason;
use super::substitute::substitute;
use super::walrus_refusal::walrus_refusal;
use super::{CallPlace, DefinitionLines, InlineFile, InlineRefusal, InlineRequest, InlineRewrite};
use ting::InlineParam;
use crate::line_of::line_of;
use crate::remove_symbol_lines::remove_symbol_lines;
use std::ops::Range;

pub(super) fn rewrite_inline_file(
    file: &InlineFile,
    request: &InlineRequest,
    body: &InlineBody,
    params: &[InlineParam],
    language: InlineLanguage,
    is_definition_file: bool,
    delete: Option<DefinitionLines>,
) -> Result<InlineRewrite, InlineRefusal> {
    let name = &request.name;
    let (InlineBody::Value(source) | InlineBody::Statement(source)) = body;
    let forms = body_forms(source, language).map_err(|reason| InlineRefusal {
        kind: super::InlineRefusalKind::Refused, path: Some(file.path.clone()), line: None,
        reason: format!("the body of `{name}` cannot be read safely: {reason}"),
    })?;
    let mut calls = file.calls.clone();
    calls.sort_by_key(|call| call.start_byte);
    let mut result = InlineRewrite {
        path: file.path.clone(), content: file.content.clone(), lines_changed: Vec::new(),
        unverified: Vec::new(), deleted_lines: delete,
    };
    let mut before = Vec::new();
    let mut after = Vec::new();
    let refuse = |line, reason| InlineRefusal {
        kind: super::InlineRefusalKind::Refused, path: Some(file.path.clone()), line: Some(line), reason,
    };
    let content = std::str::from_utf8(&file.content);
    let binds = std::cell::LazyCell::new(|| {
        let text = content.map_err(|_| String::from("invalid UTF-8"))?;
        bound_names(text, language, !is_definition_file).map(|names| (text, names))
    });
    for call in calls {
        let line = line_of(&file.content, call.start_byte);
        let site = format!("{} line {line}", file.path);
        let Some(text) = verified_call(file, call, name, language, &site)
            .map_err(|reason| refuse(line, reason))? else {
            result.unverified.push(call);
            continue;
        };
        let args = text.args.iter().map(|range| std::str::from_utf8(&file.content[range.clone()]))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| refuse(line, format!("the call at {site} cannot be read safely: invalid UTF-8")))?;
        let binding_error = |f: String| refuse(line, format!("the call at {site} cannot be inlined: {f}"));
        method_receiver(request, params, language, text.start < call.start_byte).map_err(binding_error)?;
        let bound = bind_args(&args, params, language).map_err(binding_error)?;
        let (content, names) = binds.as_ref().map_err(|f| {
            refuse(line, format!("the calling code in {} cannot be read safely: {f}", file.path))
        })?;
        let body_error = |f: String| refuse(line, format!("the body of `{name}` {f}"));
        check_bindings(source, params, &forms, names, &bound, language, &site).map_err(body_error)?;
        if let Some(reason) = walrus_refusal(&forms, params, content, text.start..text.end, &site) {
            return Err(body_error(reason));
        }
        if !is_definition_file {
            check_names(source, params, &forms, language, &site).map_err(body_error)?;
        }
        let replacement = replacement(body, params, &bound, &forms, language, text.statement, &site)
            .map_err(body_error)?;
        let last = line_of(&file.content, text.end - 1);
        if delete.is_some_and(|d| line <= d.end_line && last >= d.start_line) {
            return Err(refuse(line, format!("the call at {site} is inside the definition of `{name}`")));
        }
        result.lines_changed.extend(line..=last);
        let edits = if delete.is_some_and(|d| line < d.start_line) { &mut before } else { &mut after };
        edits.push((text.start..text.end, match_line_endings(&replacement, &file.content)));
    }
    result.lines_changed.dedup();
    apply(&mut result.content, after);
    if let Some(d) = delete {
        result.content = remove_symbol_lines(&result.content, d.start_line, d.end_line, name, false)
            .map_err(|r| refuse(d.start_line, r.to_string()))?.content;
    }
    apply(&mut result.content, before);
    Ok(result)
}

fn apply(content: &mut Vec<u8>, mut edits: Vec<(Range<usize>, String)>) {
    edits.dedup();
    for (range, text) in edits.into_iter().rev() {
        content.splice(range, text.bytes());
    }
}

fn verified_call(
    file: &InlineFile,
    call: CallPlace,
    name: &str,
    language: InlineLanguage,
    site: &str,
) -> Result<Option<CallText>, String> {
    if call.side_effects {
        return Err(side_effects_reason(site));
    }
    if !call.verified {
        return Ok(None);
    }
    read_call(&file.content, call, name, language).map(Some).map_err(|f| {
        if f.starts_with("is ") {
            format!("the call at {site} {f}")
        } else {
            format!("the call at {site} cannot be read safely: {f}")
        }
    })
}

fn replacement(
    body: &InlineBody,
    params: &[InlineParam],
    bound: &[String],
    forms: &[Form],
    language: InlineLanguage,
    statement: bool,
    site: &str,
) -> Result<String, String> {
    let (InlineBody::Value(text) | InlineBody::Statement(text)) = body;
    if !statement && matches!(body, InlineBody::Statement(_)) {
        return Err(format!("is a statement and the call at {site} uses its value"));
    }
    let value = substitute(text, params, bound, forms, language).map_err(|f| format!("cannot be read safely: {f}"))?;
    if !statement && !is_atomic(&value, language) {
        return Ok(format!("({value})"));
    }
    Ok(value)
}
