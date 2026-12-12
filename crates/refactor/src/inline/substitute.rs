use super::free_identifiers::free_identifiers;
use super::is_atomic::is_atomic;
use super::language::Language;
use super::InlineParam;

pub(super) fn substitute(
    body: &str,
    params: &[InlineParam],
    args: &[String],
    language: Language,
) -> Result<String, String> {
    let mut result = String::new();
    let mut copied = 0;
    for span in free_identifiers(body, language)? {
        let tail = body[span.end..].trim_start();
        if language == Language::Rust && tail.starts_with('!') && !tail.starts_with("!=") {
            continue;
        }
        let Some(index) = params.iter().position(|p| p.name.as_deref() == Some(&body[span.clone()])) else {
            continue;
        };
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
