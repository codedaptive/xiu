use crate::plan_found_symbol::plan_found_symbol;
use crate::resolve_refusal::resolve_refusal;
use crate::{EditSymbolRefusal, EditSymbolRequest, PlannedWrite, ResolvedEdit, TingClient};
use std::path::Path;

pub fn plan_resolved_edit_symbol_on<T: TingClient + ?Sized>(
    disk: &dyn files::Disk,
    repo: &Path,
    walls: Option<&str>,
    request: &EditSymbolRequest,
    resolved: &ResolvedEdit,
    ting: &T,
) -> Result<PlannedWrite, EditSymbolRefusal> {
    let file = Path::new(resolved.path());
    files::resolve_path_on(disk, repo, walls, file, true).map_err(resolve_refusal)?;
    let current = files::read_within(disk, repo, walls, file).map_err(resolve_refusal)?;
    plan_found_symbol(repo, request, resolved.found(), current.as_ref().map(|c| c.bytes.as_slice()), ting)
}
