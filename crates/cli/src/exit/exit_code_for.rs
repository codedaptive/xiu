use super::ExitCode;
use crate::answer::Outcome;

/// The exit code for an answer's outcome. `Usage` has no outcome: a command that cannot be read never makes an
/// answer.
pub fn exit_code_for(outcome: Outcome) -> ExitCode {
    match outcome {
        Outcome::Written | Outcome::Planned => ExitCode::Done,
        Outcome::Refused => ExitCode::Refused,
        Outcome::Unavailable => ExitCode::Unavailable,
        Outcome::Stale => ExitCode::Stale,
        Outcome::Failed => ExitCode::DiskFailed,
    }
}
