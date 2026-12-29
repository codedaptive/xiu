use super::{TsImportError, TsPolicy};

#[test]
fn ts_import_edits_error_from_policy() {
    for (policy, reason) in [
        (TsPolicy::Alias, "alias disabled"),
        (TsPolicy::ReExport, "re-export disabled"),
        (TsPolicy::TypeImport, "type import disabled"),
    ] {
        assert_eq!(TsImportError::from(policy), TsImportError { policy: Some(policy), reason: reason.to_string() });
    }
}
