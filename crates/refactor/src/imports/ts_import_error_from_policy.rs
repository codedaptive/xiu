use super::{TsImportError, TsPolicy};

impl From<TsPolicy> for TsImportError {
    fn from(policy: TsPolicy) -> Self {
        let reason = match policy {
            TsPolicy::Alias => "alias disabled",
            TsPolicy::ReExport => "re-export disabled",
            TsPolicy::TypeImport => "type import disabled",
        };
        Self { policy: Some(policy), reason: reason.into() }
    }
}
