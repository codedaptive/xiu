use super::{move_error, MoveAnswers};
use crate::answer::{Answer, Outcome, RefusalKind};
use refactor::{ImportEdit, ImportLine, ImportRefusal, ModuleCrates, ModulePath};

pub(super) fn import_changes(
    a: &MoveAnswers<'_>, path: &str, imports: &[ting::ImportLine], lines: &[&str],
) -> Result<Vec<ImportEdit>, Box<Answer>> {
    let old = &a.modules[&a.source.file];
    let new = &a.modules[a.target];
    let crates = ModuleCrates {
        old_module: old.crate_name.clone(), new_module: new.crate_name.clone(),
        file: a.modules[path].crate_name.clone(),
    };
    let imports: Vec<_> = imports.iter().map(|i| ImportLine {
        line: usize::try_from(i.line).unwrap_or(usize::MAX), text: i.text.clone(),
        names: i.names.clone(), from: i.from.clone(),
    }).collect();
    let module = |m: &ting::FileModulePath| m.module_path.clone().map(ModulePath)
        .ok_or_else(|| move_error(Outcome::Refused, format!("{}: no module path", m.file)));
    refactor::import_edits(a.language, &a.source.name, &module(old)?, &module(new)?, &crates, &imports, lines)
        .map_err(|e| {
            let outcome = match e {
                ImportRefusal::UnsupportedLanguage { .. } => Outcome::Unavailable,
                _ => Outcome::Refused,
            };
            let mut answer = move_error(outcome, format!("{path}: {e}"));
            answer.kind = (outcome == Outcome::Refused).then_some(RefusalKind::ImportRefused);
            answer
        })
}
