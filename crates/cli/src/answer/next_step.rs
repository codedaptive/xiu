use super::Outcome;

/// The next step an answer ends with, by its outcome.
pub fn next_step(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Written => "pass new_hash as base_hash on your next change to this file",
        Outcome::Planned => "run it again without --dry-run to write it",
        Outcome::Refused => "fix what the reason names and run it again; nothing was written",
        Outcome::Stale => "read the file again and pass its new hash as base_hash; nothing was written",
        Outcome::Failed => "check the disk and the file's permissions, then run it again; nothing was written",
        Outcome::Unavailable => {
            "install or update ccting so it answers what this command needs, then run it again; nothing was written"
        }
    }
}
