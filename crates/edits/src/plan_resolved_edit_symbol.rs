use crate::plan_found_symbol::plan_found_symbol;
use crate::resolve_refusal::resolve_refusal;
use crate::{EditSymbolRefusal, EditSymbolRequest, PlannedWrite, ResolvedEdit, TingClient};
use std::path::Path;

pub fn plan_resolved_edit_symbol(
    repo: &Path,
    walls: Option<&str>,
    request: &EditSymbolRequest,
    resolved: &ResolvedEdit,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, EditSymbolRefusal> {
    let file = Path::new(resolved.path());
    files::resolve_path(repo, walls, file, true).map_err(resolve_refusal)?;
    let current = files::read_current_at(repo, file).map_err(resolve_refusal)?;
    plan_found_symbol(repo, request, resolved.found(), current.as_deref(), ting)
}
