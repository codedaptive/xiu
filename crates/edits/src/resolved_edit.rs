use ting::FoundSymbol;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedEdit {
    pub(crate) found: FoundSymbol,
}
