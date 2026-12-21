use crate::plan_found_symbol::plan_found_symbol;
use crate::resolve_refusal::resolve_refusal;
use crate::{EditSymbolRefusal, EditSymbolRequest, PlannedWrite, ResolvedEdit, TingClient};
use std::path::Path;

pub fn plan_resolved_edit_symbol_on(
    disk: &dyn files::Disk,
    repo: &Path,
    walls: Option<&str>,
    request: &EditSymbolRequest,
    resolved: &ResolvedEdit,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, EditSymbolRefusal> {
    let file = Path::new(resolved.path());
    let current = files::read_within(disk, repo, walls, file).map_err(resolve_refusal)?;
    if current.is_none()
        && disk.symlink_metadata(&repo.join(file)).is_ok_and(|entry| entry.kind == files::EntryKind::Symlink)
    {
        return Err(resolve_refusal(files::FilesError::refused(file, "is a dangling symlink")));
    }
    plan_found_symbol(repo, request, resolved.found(), current.as_ref().map(|c| c.bytes.as_slice()), ting)
}
