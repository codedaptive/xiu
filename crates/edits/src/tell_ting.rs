use crate::TingClient;
use std::path::Path;
use ting::Part;

/// Tells Ting that `paths` (relative to `repo`) changed, after their writes, in one A4 call. `None`: Ting took every
/// change, or `paths` is empty (then Ting is not asked at all). `Some(note)`: it was not told, and the note says why,
/// naming each refused path. An A4 failure never undoes or fails a write; it is only this note: this function words
/// it, and the caller keeps the writes whatever it says.
pub fn tell_ting(ting: &dyn TingClient, repo: &Path, paths: &[&str]) -> Option<String> {
    if paths.is_empty() {
        return None;
    }
    if !ting.answers(Part::A) {
        return Some(not_told("Code Chi Ting does not answer part A"));
    }
    match ting.changed(repo, paths) {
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
