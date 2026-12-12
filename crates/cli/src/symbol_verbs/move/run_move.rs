use super::MoveRequest;
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::{Verb, VerbCall};
use crate::symbol_verbs::{PartBTing, PartCTing};
use edits::TingClient;
use std::path::Path;

pub fn run_move(
    request: &MoveRequest,
    call: &VerbCall,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    ting: &dyn TingClient,
    parts: (&dyn PartBTing, &dyn PartCTing),
) -> Answer {
    let _ = (request, call, repo, walls, kept, ting, parts);
    file_answer(Verb::Move, Outcome::Refused, vec![], Some("`move` is not in this build yet".into()))
}
