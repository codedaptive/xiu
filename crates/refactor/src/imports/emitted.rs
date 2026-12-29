pub(super) fn emitted(file: &str) -> Option<&'static str> {
    match file.rsplit_once('.')?.1 {
        "ts" | "tsx" => Some(".js"),
        "mts" => Some(".mjs"),
        "cts" => Some(".cjs"),
        _ => None,
    }
}
