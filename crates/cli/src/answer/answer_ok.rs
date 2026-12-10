use super::{Answer, Outcome};

impl Answer {
    /// Whether the command did what was asked: written, or planned on a dry run.
    pub fn ok(&self) -> bool {
        matches!(self.outcome, Outcome::Written | Outcome::Planned)
    }
}
