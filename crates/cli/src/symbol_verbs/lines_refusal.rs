pub fn lines_refusal(path: &str, refusal: &refactor::SymbolLinesRefusal) -> String {
    match refusal.line() {
        Some(line) => format!("{path}:{line}: {}", refusal.reason()),
        None => format!("{path}: {}", refusal.reason()),
    }
}
