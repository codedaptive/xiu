use crate::SymbolLinesRefusal;

impl SymbolLinesRefusal {
    pub fn placed(&self, path: &str) -> String {
        match self.line() {
            Some(line) => format!("{path}:{line}: {}", self.reason()),
            None => format!("{path}: {}", self.reason()),
        }
    }
}
