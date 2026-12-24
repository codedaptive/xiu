use crate::SymbolLinesRefusal;

impl SymbolLinesRefusal {
    pub fn line(&self) -> Option<usize> {
        match self {
            Self::OutsideFile { .. } => None,
            Self::PartedRun { line }
            | Self::MultiLineAttribute { line }
            | Self::BlockComment { line }
            | Self::Unreadable { line }
            | Self::Annotation { line }
            | Self::OtherCode { line } => Some(*line),
        }
    }
}
