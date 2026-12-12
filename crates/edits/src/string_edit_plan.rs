use crate::LinesChanged;

/// A planned string edit: the file's whole new text and the lines of it that changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringEditPlan {
    pub new_text: String,
    pub lines_changed: LinesChanged,
}
