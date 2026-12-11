use crate::plan_found_symbol::plan_found_symbol;
use crate::resolve_symbol::resolve_symbol;
use crate::{EditSymbolRefusal, EditSymbolRequest, PlannedWrite, TingClient};
use std::path::Path;

/// Works out an `edit` change, writing nothing: asks Ting (A1) for the symbol the request names, reads the file
/// that holds it (a read failure is `Disk`), and plans the span's replacement on those bytes, checked against
/// Ting's hash and the request's base_hash and old_source, then parse-checked. Writing the plan, and telling Ting
/// of it (A4), go through `apply_within`.
pub fn plan_edit_symbol(
    repo: &Path,
    request: &EditSymbolRequest,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, EditSymbolRefusal> {
    let found = resolve_symbol(ting, repo, &request.symbol)?;
    let current = files::read_current(&repo.join(&found.place.file)).map_err(EditSymbolRefusal::Disk)?;
    plan_found_symbol(repo, request, &found, current.as_deref(), ting)
}
