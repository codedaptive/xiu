use crate::resolve_symbol::resolve_symbol;
use crate::{EditSymbolRefusal, EditSymbolRequest, ResolvedEdit, TingClient};
use std::path::Path;

pub fn resolve_edit_symbol<T: TingClient + ?Sized>(
    repo: &Path,
    request: &EditSymbolRequest,
    ting: &T,
) -> Result<ResolvedEdit, EditSymbolRefusal> {
    resolve_symbol(ting, repo, &request.symbol).map(ResolvedEdit::new)
}
