use crate::ResolvedEdit;
use ting::FoundSymbol;

impl ResolvedEdit {
    pub(crate) fn new(found: FoundSymbol) -> Self {
        Self { found }
    }
}
