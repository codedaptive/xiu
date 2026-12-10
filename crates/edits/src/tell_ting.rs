use crate::TingClient;
use std::path::Path;
use ting::Part;

/// Tells Ting that `path` (relative to `repo`) changed, after its write (A4). `None`: Ting took the change.
/// `Some(note)`: it was not told, and the note says why. An A4 failure never undoes or fails the write; it is only
/// this note: this function words it, and apply keeps the write whatever it says.
pub(crate) fn tell_ting(ting: &dyn TingClient, repo: &Path, path: &str) -> Option<String> {
    if !ting.answers(Part::A) {
        return Some(not_told("Code Chi Ting does not answer part A"));
    }
    match ting.changed(repo, &[path]) {
        Err(error) => Some(not_told(&error.to_string())),
        Ok(answer) if answer.refused.is_empty() => None,
        Ok(answer) => {
            let refused: Vec<String> = answer
                .refused
                .iter()
                .map(|refused| format!("Ting refused {}: {}", refused.path, refused.reason))
                .collect();
            Some(not_told(&refused.join("; ")))
        }
    }
}

fn not_told(why: &str) -> String {
    format!("Code Chi Ting was not told of the change: {why}")
}
