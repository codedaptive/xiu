// codechi:test zut
use super::InlineRequest;
use ting::{InlineVerdict, RefusalReason};

#[test]
fn inline_request_default() {
    let request = InlineRequest::default();
    assert_eq!(request.name, "");
    assert_eq!(request.language, "");
    assert_eq!(request.definition_path, "");
    assert_eq!(request.definition_source, "");
    assert_eq!(request.verdict, InlineVerdict::Refused { reason: RefusalReason::Other(String::new()) });
    assert!(request.files.is_empty());
    assert_eq!(request.delete, None);
}
