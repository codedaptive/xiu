use crate::ting_error::TingError;

#[test]
fn ting_error_display_rows() {
    let rows = [
        (TingError::NotAvailable, "Code Chi Ting is not available"),
        (
            TingError::Failed { code: Some(1), stderr: "  no index here\n".to_string() },
            "ccting failed (exit 1): no index here",
        ),
        (
            TingError::Failed { code: None, stderr: "killed\n".to_string() },
            "ccting failed (exit signal): killed",
        ),
        (
            TingError::Unreadable { detail: "expected value at line 1 column 1".to_string() },
            "ccting's answer could not be read: expected value at line 1 column 1",
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected, "error {error:?}");
    }
}
