use crate::{plan_edit_symbol_within, EditSymbolRefusal, EditSymbolRequest, PlannedWrite, TingClient};
use std::path::Path;

pub fn plan_edit_symbol(
    repo: &Path,
    request: &EditSymbolRequest,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, EditSymbolRefusal> {
    plan_edit_symbol_within(repo, None, request, ting)
}
