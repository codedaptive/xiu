use crate::identifier_byte::identifier_byte;
use super::inline_language::InlineLanguage;
use ting::InlineParam;

pub(super) fn bind_args(
    args: &[&str],
    params: &[InlineParam],
    language: InlineLanguage,
) -> Result<Vec<String>, String> {
    if let Some(param) = params.iter().find(|p| p.name.is_none()) {
        return Err(format!("parameter `{}` has no single name", param.text));
    }
    let mut values: Vec<_> = args.iter().map(|arg| arg.trim()).collect();
    if language == InlineLanguage::Python {
        if let Some(param) = params.iter().find(|p| p.text.starts_with('*')) {
            return Err(format!("parameter `{}` collects extra arguments", param.text));
        }
        if values.iter().any(|arg| arg.starts_with('*')) {
            return Err("a star argument".into());
        }
        values = bind_python(&values, params)?;
    }
    if args.len() != params.len() {
        return Err(format!("{} arguments for {} parameters", args.len(), params.len()));
    }
    Ok(values.into_iter().map(str::to_owned).collect())
}

fn bind_python<'a>(args: &[&'a str], params: &[InlineParam]) -> Result<Vec<&'a str>, String> {
    let mut bound = vec![None; params.len()];
    let mut saw_keyword = false;
    for (index, &arg) in args.iter().enumerate() {
        if let Some((name, value)) = keyword(arg) {
            saw_keyword = true;
            let slot = params.iter().position(|p| p.name.as_deref() == Some(name))
                .ok_or_else(|| format!("unknown keyword `{name}`"))?;
            if bound[slot].replace(value).is_some() {
                return Err(format!("`{name}` given twice"));
            }
        } else if saw_keyword {
            return Err("a positional argument after a keyword".into());
        } else if let Some(slot) = bound.get_mut(index) {
            *slot = Some(arg);
        }
    }
    Ok(bound.into_iter().flatten().collect())
}

fn keyword(arg: &str) -> Option<(&str, &str)> {
    let (left, value) = arg.split_once('=')?;
    let name = left.trim_end();
    if value.starts_with('=') || name.is_empty() || name.as_bytes()[0].is_ascii_digit() {
        return None;
    }
    name.bytes().all(identifier_byte).then(|| (name, value.trim()))
}
