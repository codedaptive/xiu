use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use std::path::Path;

/// The refusal for a command path `path` that overlaps the kept record `record`: its reason names the path, the batch
/// and the record's paths outside the walls, `/` joining the parts of each path and `, ` separating the paths. Its
/// next step is left empty for `report_recovery` to fill with the step that recovers the record.
pub fn kept_refusal(verb: Verb, record: &files::Kept, path: &str) -> Answer {
    let held: Vec<String> = record.paths.iter().map(|held| slash_joined(held)).collect();
    let reason = format!(
        "`{path}` overlaps batch {}, kept pending because it names paths outside the walls: {}",
        record.batch_id,
        held.join(", ")
    );
    let mut answer = file_answer(verb, Outcome::Refused, Vec::new(), Some(reason));
    answer.next = String::new();
    answer
}

fn slash_joined(path: &Path) -> String {
    path.iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/")
}
