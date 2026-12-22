// codechi:test zut
use super::unverified_delete_refusal::unverified_delete_refusal;
use super::{CallPlace, DefinitionLines, InlineFile, InlineRefusal, InlineRefusalKind, InlineRequest};

#[test]
fn unverified_delete_refusal_rows() {
    let verified = CallPlace { start_byte: 0, end_byte: 3, verified: true, side_effects: false };
    let early = CallPlace { start_byte: 5, end_byte: 8, verified: false, side_effects: false };
    let late = CallPlace { start_byte: 10, end_byte: 13, verified: false, side_effects: false };
    let first = InlineFile { path: "first.rs".into(), content: b"f();".to_vec(), calls: vec![verified] };
    let second = InlineFile {
        path: "second.rs".into(), content: b"aaaa f();\nf();".to_vec(), calls: vec![late, early],
    };
    let request = InlineRequest {
        name: "add".into(), delete: Some(DefinitionLines { start_line: 1, end_line: 1 }),
        files: vec![first.clone(), second.clone()], ..Default::default()
    };
    for (label, input, expected) in [
        ("no delete", InlineRequest { delete: None, ..request.clone() }, None),
        ("all verified", InlineRequest { files: vec![first], ..request.clone() }, None),
        ("lowest byte in second file", request.clone(), Some(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("second.rs".into()), line: Some(1),
            reason: "the call at second.rs line 1 is unverified, so `add` cannot be deleted".into(),
        })),
        ("first file wins", InlineRequest {
            files: vec![InlineFile {
                path: "first.rs".into(), content: b"aaaa f();\nf();".to_vec(), calls: vec![late],
            }, second], ..request
        }, Some(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("first.rs".into()), line: Some(2),
            reason: "the call at first.rs line 2 is unverified, so `add` cannot be deleted".into(),
        })),
    ] {
        assert_eq!(unverified_delete_refusal(&input), expected, "{label}");
    }
}
