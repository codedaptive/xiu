use ting::FoundSymbol;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedEdit {
    found: FoundSymbol,
}

impl ResolvedEdit {
    pub(crate) fn new(found: FoundSymbol) -> Self {
        Self { found }
    }

    pub fn path(&self) -> &str {
        &self.found.place.file
    }

    pub(crate) fn found(&self) -> &FoundSymbol {
        &self.found
    }
}
