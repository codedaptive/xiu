use std::fmt;

/// Why the string-edit planner refused. Each prints as the one-sentence `reason` of a refused answer (exit 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanRefusal {
    EmptyOldString,
    NotFound,
    Ambiguous { count: usize },
}

impl fmt::Display for PlanRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlanRefusal::EmptyOldString => write!(f, "old_string is empty, so there is no text to find."),
            PlanRefusal::NotFound => write!(f, "old_string was not found in the file."),
            PlanRefusal::Ambiguous { count } => write!(
                f,
                "old_string was found {count} times; pass replace_all or give more context to match one."
            ),
        }
    }
}
