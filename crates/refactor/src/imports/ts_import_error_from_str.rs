use super::TsImportError;

impl From<&str> for TsImportError {
    fn from(reason: &str) -> Self {
        reason.to_string().into()
    }
}
