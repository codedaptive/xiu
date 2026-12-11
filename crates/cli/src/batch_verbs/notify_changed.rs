use edits::TingClient;
use std::path::Path;
use ting::Part;

/// Tells Ting once that `paths` (relative to `repo`) changed, after a batch, an undo or a recovery wrote
/// them (A4). `None`: Ting took the change, or there was nothing to tell. `Some(note)`: Ting was not told, and the
/// one sentence says why, in the words the edits crate uses for a one-file write. The write stands either way.
pub fn notify_changed(ting: &dyn TingClient, repo: &Path, paths: &[String]) -> Option<String> {
    if paths.is_empty() {
        return None;
    }
    if !ting.answers(Part::A) {
        return Some(not_told("Code Chi Ting does not answer part A"));
    }
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    match ting.changed(repo, &paths) {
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
