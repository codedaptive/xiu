use super::{MoveInput, MoveOutcome, MoveRefusal};
use crate::ModulePath;

pub(super) fn module(facts: &MoveInput<'_>, path: &str) -> Result<ModulePath, MoveRefusal> {
    facts.modules.get(path).and_then(|m| m.module_path.clone()).map(ModulePath).ok_or_else(|| MoveRefusal {
        outcome: MoveOutcome::Refused, kind: None, policy: None, reason: format!("{path}: no module path"),
    })
}
