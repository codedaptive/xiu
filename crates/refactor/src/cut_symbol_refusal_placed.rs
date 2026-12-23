use crate::CutSymbolRefusal;

impl CutSymbolRefusal {
    pub fn placed(&self, path: &str) -> String {
        match self {
            Self::Lines(r) => r.placed(path),
            Self::Remove(e) => format!("{path}: {e}"),
        }
    }
}
