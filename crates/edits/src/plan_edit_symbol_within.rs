use crate::{plan_resolved_edit_symbol, resolve_edit_symbol, EditSymbolRefusal, EditSymbolRequest};
use crate::{PlannedWrite, TingClient};
use std::path::Path;

pub fn plan_edit_symbol_within(
    repo: &Path,
    walls: Option<&str>,
    request: &EditSymbolRequest,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, EditSymbolRefusal> {
    let resolved = resolve_edit_symbol(repo, request, ting)?;
    plan_resolved_edit_symbol(repo, walls, request, &resolved, ting)
}
