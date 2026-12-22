use crate::{RemoveRefusal, SymbolLinesRefusal};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CutSymbolRefusal {
    Lines(SymbolLinesRefusal),
    Remove(RemoveRefusal),
}
