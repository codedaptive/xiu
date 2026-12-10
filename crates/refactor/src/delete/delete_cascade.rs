// Delete with a cascade mode (SPEC-ting-xiu B2, B3; ACCEPT A18), driven by Ting's answers given as data and a
// remover the caller passes, so this crate does no I/O.
use crate::delete::cascade_chain::cascade_chain;
use crate::delete::cascade_mode::CascadeMode;
use crate::delete::cascade_outcome::CascadeOutcome;
use crate::delete::decide_delete::decide_delete;
use crate::delete::decision::Decision;
use crate::delete::reach_answers::ReachAnswers;

/// Deletes `root` in `mode`, calling `remove` once per symbol removed.
///
/// The root must pass `decide_delete` on its B2 answer first, in every mode, or the call is `Refused` and nothing is
/// removed. `Off` removes the root. `Preview` returns the B3 chain and removes nothing. `Apply` removes the root, then
/// each later chain member in order after asking B2 again and deciding; the first member refused ends the call as
/// `Stopped`, with what was removed before it. A remover error is returned at once; members already removed stay
/// removed.
pub fn delete_cascade<E>(
    root: &str,
    mode: CascadeMode,
    allow_test_callers: bool,
    answers: &impl ReachAnswers,
    mut remove: impl FnMut(&str) -> Result<(), E>,
) -> Result<CascadeOutcome, E> {
    if let Decision::Refused(reason) = decide_delete(&answers.reachable(root), allow_test_callers) {
        return Ok(CascadeOutcome::Refused { reason });
    }
    let chain = match mode {
        CascadeMode::Off => vec![root.to_string()],
        CascadeMode::Preview => return Ok(CascadeOutcome::Previewed { chain: cascade_chain(root, answers) }),
        CascadeMode::Apply => cascade_chain(root, answers),
    };
    let mut removed = Vec::with_capacity(chain.len());
    for (index, member) in chain.into_iter().enumerate() {
        if index > 0 {
            if let Decision::Refused(reason) = decide_delete(&answers.reachable(&member), allow_test_callers) {
                return Ok(CascadeOutcome::Stopped { removed, at: member, reason });
            }
        }
        remove(&member)?;
        removed.push(member);
    }
    Ok(CascadeOutcome::Removed { removed })
}
