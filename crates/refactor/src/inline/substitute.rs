use super::inline_language::InlineLanguage;
use super::free_identifiers::free_identifiers;
use super::form::Form;
use super::parameter_index::parameter_index;
use super::is_atomic::is_atomic;
use ting::InlineParam;

pub(super) fn substitute(
    body: &str,
    params: &[InlineParam],
    args: &[String],
    forms: &[Form],
    language: InlineLanguage,
) -> Result<String, String> {
    let mut result = String::new();
    let mut copied = 0;
    for span in free_identifiers(body, language)? {
        let Some(index) = parameter_index(body, &span, params, forms, language) else {
            continue;
        };
        let tail = body[span.end..].trim_start();
        result.push_str(&body[copied..span.start]);
        let arg = &args[index];
        let numeric_receiver = tail.starts_with('.') && !tail.starts_with("..")
            && arg.as_bytes().first().is_some_and(u8::is_ascii_digit);
        if !numeric_receiver && is_atomic(arg, language) {
            result.push_str(arg);
        } else {
            result.push('(');
            result.push_str(arg);
            result.push(')');
        }
        copied = span.end;
    }
    result.push_str(&body[copied..]);
    Ok(result)
}
