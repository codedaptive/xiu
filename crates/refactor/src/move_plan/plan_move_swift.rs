use super::{MoveInput, MoveOutcome, MoveRefusal, MoveWrite, plan_with_imports};
use ting::ReferencesAnswer;

pub fn plan_move_swift(
    input: &MoveInput<'_>, refs: &ReferencesAnswer, dependencies: &[ReferencesAnswer],
) -> Result<Vec<MoveWrite>, MoveRefusal> {
    if input.language != "swift" {
        return Err(MoveRefusal {
            outcome: MoveOutcome::Unavailable, kind: None,
            policy: None, reason: format!("Swift moves are not supported for {}", input.language),
        });
    }
    plan_with_imports(input, refs, dependencies, |_| Ok(Vec::new()))
}
