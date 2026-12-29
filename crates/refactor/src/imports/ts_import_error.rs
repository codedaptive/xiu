use super::TsPolicy;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct TsImportError {
    pub(crate) policy: Option<TsPolicy>,
    pub(crate) reason: String,
}
