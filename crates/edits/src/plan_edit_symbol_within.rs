use crate::plan_found_symbol::plan_found_symbol;
use crate::read_refusal::read_refusal;
use crate::resolve_refusal::resolve_refusal;
use crate::resolve_symbol::resolve_symbol;
use crate::{EditSymbolRefusal, EditSymbolRequest, PlannedWrite, TingClient};
use std::path::Path;

pub fn plan_edit_symbol_within(
    repo: &Path,
    walls: Option<&str>,
    request: &EditSymbolRequest,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, EditSymbolRefusal> {
    let found = resolve_symbol(ting, repo, &request.symbol)?;
    let file = Path::new(&found.place.file);
    let resolved = files::resolve_path(repo, walls, file, true).map_err(resolve_refusal)?;
    let current = files::read_current(&resolved).map_err(|error| read_refusal(error, file))?;
    plan_found_symbol(repo, request, &found, current.as_deref(), ting)
}
