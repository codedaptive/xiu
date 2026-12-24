use crate::SymbolLinesRefusal;

impl SymbolLinesRefusal {
    pub fn reason(&self) -> String {
        match self {
            Self::OutsideFile { start_line, end_line, line_count } => {
                format!("lines {start_line} to {end_line} are outside the file of {line_count} lines")
            }
            Self::PartedRun { .. } => "an attribute, decorator or doc line parted from the symbol".into(),
            Self::MultiLineAttribute { .. } => {
                "the last line of an attribute or decorator over several lines".into()
            }
            Self::BlockComment { .. } => {
                "a block comment over several lines or a doc block, which may hide an attribute".into()
            }
            Self::Unreadable { .. } => "a literal that does not close on the line".into(),
            Self::Annotation { .. } => "an annotation or attribute Xiu does not read yet".into(),
            Self::OtherCode { .. } => "other code shares the symbol's line".into(),
        }
    }
}
