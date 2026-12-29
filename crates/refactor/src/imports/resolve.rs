use super::relative_path::relative_path;

pub(super) fn resolve(importer: &str, from: &str) -> Option<String> {
    if !from.starts_with("./") && !from.starts_with("../") {
        return None;
    }
    relative_path(importer, from)
}
