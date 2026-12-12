// A refusal of a whole plan, naming the file that refused.
use crate::refusal::Refusal;

/// One file's refusal, naming the file, that refuses a whole plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRefusal {
    pub path: String,
    pub refusal: Refusal,
}
