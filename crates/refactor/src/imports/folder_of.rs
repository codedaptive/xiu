pub(super) fn folder_of(module: &str) -> Option<&str> {
    if module == "index" {
        return Some("");
    }
    module.strip_suffix("/index")
}
