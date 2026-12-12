use super::move_error;
use crate::answer::{Answer, Outcome};

pub(super) fn stale(path: &str) -> Box<Answer> {
    move_error(Outcome::Stale, format!("{path}: stale hash"))
}
