use crate::plan_found_symbol::plan_found_symbol;
use crate::resolve_symbol::resolve_symbol;
use crate::{EditSymbolRefusal, EditSymbolRequest, Outcome, PlannedWrite, TingClient};
use files::FilesError;
use std::path::Path;

pub fn plan_edit_symbol_within(
    repo: &Path,
    walls: Option<&str>,
    request: &EditSymbolRequest,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, EditSymbolRefusal> {
    let found = resolve_symbol(ting, repo, &request.symbol)?;
    let file = Path::new(&found.place.file);
    let resolved = files::resolve_path(repo, walls, file, true).map_err(|error| match error {
        FilesError::Refused { .. } => EditSymbolRefusal::Answer {
            outcome: Outcome::Refused,
            reason: error.to_string(),
            candidates: vec![],
        },
        other => EditSymbolRefusal::Disk(other),
    })?;
    let current = files::read_current(&resolved).map_err(|error| match error {
        FilesError::Disk { action, source, .. } => {
            EditSymbolRefusal::Disk(FilesError::Disk { path: file.to_path_buf(), action, source })
        }
        other => EditSymbolRefusal::Disk(other),
    })?;
    plan_found_symbol(repo, request, &found, current.as_deref(), ting)
}
