use crate::{BaseHash, GuardDecision};

/// The hash guard before a write: compares the caller's `base_hash` with the file's current hash (`None` when the
/// file is missing). No `base_hash` always proceeds. A hash proceeds only on an exact match with an existing file;
/// otherwise the call is stale. `absent` proceeds only when the file is missing, and is refused when it exists.
pub fn check_base_hash(base_hash: Option<&BaseHash>, current_hash: Option<&str>) -> GuardDecision {
    match (base_hash, current_hash) {
        (None, _) | (Some(BaseHash::Absent), None) => GuardDecision::Proceed,
        (Some(BaseHash::Hash(given)), Some(current)) if given == current => GuardDecision::Proceed,
        (Some(BaseHash::Hash(given)), Some(current)) => GuardDecision::Stale {
            reason: format!("The file's hash is {current}, not the base_hash {given} that was given."),
        },
        (Some(BaseHash::Hash(given)), None) => GuardDecision::Stale {
            reason: format!("The file does not exist, so it no longer has the base_hash {given} that was given."),
        },
        (Some(BaseHash::Absent), Some(current)) => GuardDecision::Refused {
            reason: format!("The file already exists (hash {current}), but base_hash absent was given."),
        },
    }
}
