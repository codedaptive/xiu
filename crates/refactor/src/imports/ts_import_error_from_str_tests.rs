use super::TsImportError;

#[test]
fn ts_import_edits_error_from_str() {
    for reason in ["", "alias disabled", "cannot read `./a.ts`:\n  line 3"] {
        assert_eq!(TsImportError::from(reason), TsImportError { policy: None, reason: reason.to_string() });
    }
}
