/// What `apply_within` did after a good write: `note` joins the plan's parse-check note and the note on telling
/// Ting of the change (`None` when there is neither), and `ting_told` is whether Ting took the change (A4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    pub note: Option<String>,
    pub ting_told: bool,
}
