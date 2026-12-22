use crate::join_notes::join_notes;
use crate::TingClient;
use std::path::Path;
use ting::Part;

pub fn tell_ting<T: TingClient + ?Sized>(ting: &T, repo: &Path, paths: &[&str]) -> Option<String> {
    if paths.is_empty() {
        return None;
    }
    if !ting.answers(Part::A) {
        return Some(not_told("Code Chi Ting does not answer part A"));
    }
    match ting.changed(repo, paths) {
        Err(error) => Some(not_told(&error.to_string())),
        Ok(answer) => join_notes(
            answer.refused.iter().map(|refused| format!("Ting refused {}: {}", refused.path, refused.reason)),
        )
        .map(|why| not_told(&why)),
    }
}

fn not_told(why: &str) -> String {
    format!("Code Chi Ting was not told of the change: {why}")
}
