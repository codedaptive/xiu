use crate::{plan_resolved_edit_symbol_on, EditSymbolRefusal, EditSymbolRequest, PlannedWrite, ResolvedEdit, TingClient};
use std::path::Path;

pub fn plan_resolved_edit_symbol(
    repo: &Path,
    walls: Option<&str>,
    request: &EditSymbolRequest,
    resolved: &ResolvedEdit,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, EditSymbolRefusal> {
    plan_resolved_edit_symbol_on(&files::RealDisk, repo, walls, request, resolved, ting)
}
