use crate::SymbolLinesRefusal;
use std::fmt;

impl fmt::Display for SymbolLinesRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line() {
            Some(line) => write!(f, "line {line}: {}", self.reason()),
            None => f.write_str(&self.reason()),
        }
    }
}
