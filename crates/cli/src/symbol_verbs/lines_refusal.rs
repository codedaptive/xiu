pub fn lines_refusal(path: &str, refusal: &refactor::SymbolLinesRefusal) -> String {
    match refusal.to_string().strip_prefix("line ") {
        Some(location) => format!("{path}:{location}"),
        None => format!("{path}: {refusal}"),
    }
}
