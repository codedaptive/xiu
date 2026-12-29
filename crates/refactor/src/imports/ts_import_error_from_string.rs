use super::TsImportError;

impl From<String> for TsImportError {
    fn from(reason: String) -> Self {
        Self { policy: None, reason }
    }
}
