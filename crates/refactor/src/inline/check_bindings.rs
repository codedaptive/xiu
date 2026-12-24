use super::captured_name::captured_name;
use super::form::Form;
use super::shadowed_name::shadowed_name;
use super::inline_language::InlineLanguage;
use ting::InlineParam;

pub(super) fn check_bindings(
    text: &str, params: &[InlineParam], forms: &[Form], file_binds: &[String], args: &[String],
    language: InlineLanguage, site: &str,
) -> Result<(), String> {
    let unreadable = |f: String| format!("cannot be read safely: {f}");
    if let Some(id) = shadowed_name(text, params, forms, file_binds, language).map_err(unreadable)? {
        return Err(format!("reads `{id}`, which the calling code may bind at {site}"));
    }
    if let Some(id) = captured_name(text, params, args, forms, language).map_err(unreadable)? {
        return Err(format!("binds `{id}`, which an argument of the call at {site} names"));
    }
    Ok(())
}
