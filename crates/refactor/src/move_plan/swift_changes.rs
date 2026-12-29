use super::import_changes::{module, refusal};
use super::{MoveInput, MoveRefusal};
use crate::ImportEdit;
use ting::ImportLine;

pub(super) fn swift_changes(
    facts: &MoveInput<'_>, path: &str, imports: &[ImportLine], lines: &[&str], verified_use: bool,
) -> Result<Vec<ImportEdit>, MoveRefusal> {
    let new = module(facts, facts.target)?;
    crate::imports::swift_import_edits(
        &facts.source.name, &module(facts, &facts.source.file)?, &new,
        imports, lines, module(facts, path)? == new, verified_use,
    ).map_err(|error| refusal(path, error))
}
