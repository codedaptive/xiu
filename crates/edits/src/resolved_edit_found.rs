use crate::ResolvedEdit;
use ting::FoundSymbol;

impl ResolvedEdit {
    pub(crate) fn found(&self) -> &FoundSymbol {
        &self.found
    }
}
