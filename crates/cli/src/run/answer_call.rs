use crate::answer::{ting_unavailable, Answer};
use crate::args::{UsageError, VerbCall};

/// Answers one checked command. The symbol commands answer `unavailable` until Code Chi Ting is reached; the file
/// commands are not in this build, so their call is a usage error. Writes nothing.
pub fn answer_call(call: &VerbCall) -> Result<Answer, UsageError> {
    if !call.verb.is_built() {
        return Err(UsageError {
            message: format!(
                "`{}` is not in this build yet: it comes with the files and edits crates",
                call.verb.cli_name()
            ),
        });
    }
    Ok(ting_unavailable(call.verb))
}
