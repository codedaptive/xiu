use super::bound_names::bound_names;
use super::free_identifiers::free_identifiers;
use super::language::Language;

pub(super) fn captured_name(body: &str, args: &[String], language: Language) -> Result<Option<String>, String> {
    let local = bound_names(body, language, false)?;
    if local.is_empty() {
        return Ok(None);
    }
    for arg in args {
        for span in free_identifiers(arg, language)? {
            let id = &arg[span];
            if local.iter().any(|name| name == id) {
                return Ok(Some(id.to_owned()));
            }
        }
    }
    Ok(None)
}
