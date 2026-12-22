use ting::{FileSymbol, ImportLine};

pub(crate) struct HeaderFacts<'a> {
    pub name: &'a str,
    pub source_file: &'a str,
    pub target_file: &'a str,
    pub source_crate: Option<&'a str>,
    pub target_crate: Option<&'a str>,
    pub source_imports: &'a [ImportLine],
    pub target_imports: &'a [ImportLine],
    pub target_symbols: &'a [FileSymbol],
}
