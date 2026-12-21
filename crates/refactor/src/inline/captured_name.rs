pub(super) fn captured_name<I>(local: &[String], args: I) -> Result<Option<String>, String>
where
    I: IntoIterator<Item = Result<Vec<String>, String>>,
{
    if local.is_empty() {
        return Ok(None);
    }
    for arg in args {
        if let Some(id) = arg?.into_iter().find(|id| local.contains(id)) {
            return Ok(Some(id));
        }
    }
    Ok(None)
}
