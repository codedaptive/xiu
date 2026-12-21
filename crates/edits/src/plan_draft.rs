use crate::LinesChanged;
use files::Eol;

pub(crate) struct PlanDraft {
    pub(crate) new_text: String,
    pub(crate) lines_changed: LinesChanged,
    pub(crate) eol: Eol,
    pub(crate) create: bool,
}
