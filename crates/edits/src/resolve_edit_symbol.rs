use crate::resolve_symbol::resolve_symbol;
use crate::{EditSymbolRefusal, EditSymbolRequest, ResolvedEdit};
use std::path::Path;

pub fn resolve_edit_symbol(
    repo: &Path,
    request: &EditSymbolRequest,
    ting: &dyn ting::Ting,
) -> Result<ResolvedEdit, EditSymbolRefusal> {
    resolve_symbol(ting, repo, &request.symbol).map(ResolvedEdit::new)
}
