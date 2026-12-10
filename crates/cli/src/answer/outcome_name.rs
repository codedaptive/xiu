use super::Outcome;

impl Outcome {
    /// The outcome's word in text and JSON answers.
    pub fn name(self) -> &'static str {
        match self {
            Outcome::Written => "written",
            Outcome::Planned => "planned",
            Outcome::Refused => "refused",
            Outcome::Stale => "stale",
            Outcome::Unavailable => "unavailable",
            Outcome::Failed => "failed",
        }
    }
}
