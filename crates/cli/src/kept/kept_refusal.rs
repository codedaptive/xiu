use crate::answer::{file_answer, Answer, Outcome, RefusalKind};
use crate::args::Verb;
use crate::file_verbs::slashed_path;

pub fn kept_refusal(verb: Verb, record: &files::Kept, path: &str) -> Answer {
    let held: Vec<String> = record.paths.iter().map(|held| slashed_path(held)).collect();
    let reason = format!(
        "`{path}` overlaps batch {}, kept pending because it names paths outside the walls: {}",
        record.batch_id,
        held.join(", ")
    );
    let mut answer = file_answer(verb, Outcome::Refused, Vec::new(), Some(reason));
    answer.kind = Some(RefusalKind::KeptRecord);
    answer.next = String::new();
    answer
}
