use super::bind_args::bind_args;
use super::call_text::CallText;
use super::free_identifiers::free_identifiers;
use super::inline_body::InlineBody;
use super::is_atomic::is_atomic;
use super::known_name::known_name;
use super::language::Language;
use super::match_line_endings::match_line_endings;
use super::read_call::read_call;
use super::substitute::substitute;
use super::{CallPlace, DefinitionLines, InlineFile, InlineParam, InlineRefusal, InlineRewrite};
use crate::line_of::line_of;
use crate::remove_symbol_lines::remove_symbol_lines;
use std::ops::Range;

pub(super) fn rewrite_inline_file(
    file: &InlineFile,
    name: &str,
    body: &InlineBody,
    params: &[InlineParam],
    language: Language,
    is_definition_file: bool,
    delete: Option<DefinitionLines>,
) -> Result<InlineRewrite, InlineRefusal> {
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
        let bound = bind_args(&args, params, language)
            .map_err(|f| refuse(line, format!("the call at {site} cannot be inlined: {f}")))?;
        let replacement = replacement(body, params, &bound, language, is_definition_file, text.statement, &site)
            .map_err(|f| refuse(line, format!("the body of `{name}` {f}")))?;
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
        result.content = remove_symbol_lines(&result.content, d.start_line, d.end_line, name)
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
    language: Language,
    site: &str,
) -> Result<Option<CallText>, String> {
    if call.side_effects {
        return Err(format!("the call at {site} has side effects in its arguments"));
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

fn check_names(text: &str, params: &[InlineParam], language: Language, site: &str) -> Result<(), String> {
    for span in free_identifiers(text, language).map_err(|f| format!("cannot be read safely: {f}"))? {
        let tail = text[span.end..].trim_start();
        let macro_call = language == Language::Rust && tail.starts_with('!') && !tail.starts_with("!=");
        let id = &text[span];
        if !macro_call && params.iter().any(|p| p.name.as_deref() == Some(id)) {
            continue;
        }
        if !known_name(id, macro_call, language) {
            return Err(format!("names `{id}`, which may not be in scope at {site}"));
        }
    }
    Ok(())
}

fn replacement(
    body: &InlineBody,
    params: &[InlineParam],
    bound: &[String],
    language: Language,
    definition: bool,
    statement: bool,
    site: &str,
) -> Result<String, String> {
    let (InlineBody::Value(text) | InlineBody::Statement(text)) = body;
    if !definition {
        check_names(text, params, language, site)?;
    }
    if !statement && matches!(body, InlineBody::Statement(_)) {
        return Err(format!("is a statement and the call at {site} uses its value"));
    }
    let value = substitute(text, params, bound, language).map_err(|f| format!("cannot be read safely: {f}"))?;
    if !statement && !is_atomic(&value, language) {
        return Ok(format!("({value})"));
    }
    Ok(value)
}
