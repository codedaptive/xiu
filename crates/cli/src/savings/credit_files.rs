use std::collections::BTreeSet;

/// The most files one call credits: a call that changes more is credited for its first eight.
const MOST_FILES: usize = 8;

/// The files this call is credited for, in order: each candidate not already credited in this session (`seen`)
/// nor repeated in `candidates`, at most eight.
pub fn credit_files(candidates: &[String], seen: &BTreeSet<String>) -> Vec<String> {
    let mut credited: Vec<String> = Vec::new();
    for file in candidates {
        if credited.len() == MOST_FILES {
            break;
        }
        if !seen.contains(file) && !credited.contains(file) {
            credited.push(file.clone());
        }
    }
    credited
}
