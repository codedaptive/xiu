use ting::ImportLine;

pub(crate) fn import_bound_names(import: &ImportLine) -> impl Iterator<Item = (&str, String)> {
    import.names.iter().map(|entry| {
        let (path, alias) = entry.split_once(" as ").unwrap_or((entry, ""));
        let bound = if alias.is_empty() {
            path.rsplit([':', '.']).next().unwrap_or(path)
        } else { alias };
        let item = match import.from.as_deref() {
            Some(module) if !module.is_empty() => format!("{module}::{path}"),
            _ => path.to_owned(),
        };
        (bound, item)
    })
}
