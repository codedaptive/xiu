use super::{MoveInput, MoveOutcome, MoveRefusal, MoveRefusalKind};
use crate::{ImportEdit, ImportRefusal, ModuleCrates, ModulePath};

pub(crate) fn import_changes(
    facts: &MoveInput<'_>, path: &str, imports: &[ting::ImportLine], lines: &[&str],
) -> Result<Vec<ImportEdit>, MoveRefusal> {
    let old = &facts.modules[&facts.source.file];
    let new = &facts.modules[facts.target];
    let crates = ModuleCrates {
        old_module: old.crate_name.clone(), new_module: new.crate_name.clone(),
        file: facts.modules[path].crate_name.clone(),
    };
    let module = |m: &ting::FileModulePath| m.module_path.clone().map(ModulePath)
        .ok_or_else(|| MoveRefusal {
            outcome: MoveOutcome::Refused, kind: None, reason: format!("{}: no module path", m.file),
        });
    crate::import_edits(facts.language, &facts.source.name, &module(old)?, &module(new)?, &crates, imports, lines)
        .map_err(|e| {
            let (outcome, kind) = match e {
                ImportRefusal::UnsupportedLanguage { .. } => (MoveOutcome::Unavailable, None),
                _ => (MoveOutcome::Refused, Some(MoveRefusalKind::ImportRefused)),
            };
            MoveRefusal { outcome, kind, reason: format!("{path}: {e}") }
        })
}
