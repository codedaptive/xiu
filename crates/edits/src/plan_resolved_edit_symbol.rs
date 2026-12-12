use crate::plan_found_symbol::plan_found_symbol;
use crate::read_refusal::read_refusal;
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
    let path = files::resolve_path(repo, walls, file, true).map_err(resolve_refusal)?;
    let current = files::read_current(&path).map_err(|error| read_refusal(error, file))?;
    plan_found_symbol(repo, request, resolved.found(), current.as_deref(), ting)
}
