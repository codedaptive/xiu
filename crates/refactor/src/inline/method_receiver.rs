use super::inline_language::InlineLanguage;
use super::tokenize::tokenize;
use super::InlineRequest;
use ting::InlineParam;

const MISMATCH: &str = "the receiver does not match the definition";

pub(super) fn method_receiver(
    request: &InlineRequest, params: &[InlineParam], language: InlineLanguage, qualified: bool,
) -> Result<(), String> {
    let first = params.first();
    let declared = match language {
        InlineLanguage::Rust | InlineLanguage::Python => return Ok(()),
        InlineLanguage::Go => go_receiver(request, first)?,
        InlineLanguage::Swift | InlineLanguage::TypeScript => {
            let receiver = if language == InlineLanguage::Swift { "self" } else { "this" };
            match first {
                Some(param) if param.name.as_deref() == Some(receiver) => {
                    implicit_or_written(request, language, param, params.len())?;
                    true
                }
                _ => false,
            }
        }
    };
    if qualified != declared {
        return Err(MISMATCH.into());
    }
    Ok(())
}

fn go_receiver(request: &InlineRequest, first: Option<&InlineParam>) -> Result<bool, String> {
    let source = &request.definition_source;
    let (tokens, spans) = tokenize(source, InlineLanguage::Go)?;
    let [("func", 0), ("(", 0), (name, 1), ..] = tokens.as_slice() else {
        return Ok(false);
    };
    let close = tokens.iter().position(|t| *t == (")", 0)).ok_or(MISMATCH)?;
    let param = first.ok_or(MISMATCH)?;
    let written = &source[spans[1].end..spans[close].start];
    if param.name.as_deref() != Some(*name) || param.text.trim() != written.trim()
        || tokens.get(close + 1) != Some(&(request.name.as_str(), 0))
    {
        return Err(MISMATCH.into());
    }
    Ok(true)
}

fn implicit_or_written(
    request: &InlineRequest, language: InlineLanguage, param: &InlineParam, count: usize,
) -> Result<(), String> {
    let (tokens, _) = tokenize(&request.definition_source, language)?;
    let index = tokens.iter().position(|t| *t == (request.name.as_str(), 0)).ok_or(MISMATCH)?;
    let prefix = &tokens[..index];
    let method = match language {
        InlineLanguage::Swift => prefix.last() == Some(&("func", 0)),
        _ => prefix.iter().all(|t| matches!(t.0, "public" | "private" | "protected" | "static" | "override")),
    };
    let signature = &tokens[index + 1..];
    if !method || !matches!(signature.first(), Some(("(" | "<", 0))) {
        return Err(MISMATCH.into());
    }
    let open = signature.iter().position(|t| *t == ("(", 0)).ok_or(MISMATCH)?;
    let first = signature.get(open + 1).ok_or(MISMATCH)?;
    let written = *first == ("this", 1) && language == InlineLanguage::TypeScript;
    if written == param.text.is_empty() || (*first == (")", 0)) != (count == 1 && !written) {
        return Err(MISMATCH.into());
    }
    Ok(())
}
