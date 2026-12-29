// codechi:test zut
use crate::call_site::CallSite;
use crate::completeness::Completeness;
use crate::completeness_reason::CompletenessReason;
use crate::file_hash::FileHash;
use crate::inline_check_answer::InlineCheckAnswer;
use crate::inline_param::InlineParam;
use crate::inline_verdict::InlineVerdict;
use crate::parse::parse_answer;
use crate::place_kind::PlaceKind;
use crate::reason_kind::ReasonKind;
use crate::refusal_reason::RefusalReason;
use crate::ting_error::TingError;

const H: &str = "cb85d1c511d7115843c83db9891fad4243bd061d4ccf328248783276c1584628";

#[test]
fn inline_check_answer_rows() {
    let mut rows = vec![
        (
            "inlinable, one stale file, a call site of kind use",
            r#"{"id":"src/lib.rs::plus_one","inlinable":true,"body":"x + 1","params":[{"name":"x","text":"x: i32"}],"call_sites":[{"file":"src/lib.rs","line":11,"col":44,"end_col":52,"verified":true,"side_effects":false,"kind":"use"}],"files":[{"file":"src/lib.rs","hash":null,"stale":true}],"completeness":{"complete":false,"reasons":[{"kind":"not-indexed","detail":"1 file not in the index"}]},"indexState":[]}"#.to_string(),
            Some(InlineCheckAnswer {
                id: "src/lib.rs::plus_one".into(),
                verdict: InlineVerdict::Inlinable { body: "x + 1".to_string(), params: vec![InlineParam { name: Some("x".to_string()), text: "x: i32".to_string() }] },
                call_sites: vec![CallSite {
                    file: "src/lib.rs".into(),
                    line: 11,
                    col: 44,
                    end_col: 52,
                    verified: true,
                    side_effects: false,
                    kind: Some(PlaceKind::Use),
                }],
                files: vec![FileHash { file: "src/lib.rs".into(), hash: None, stale: true }],
                completeness: Some(Completeness {
                    complete: false,
                    reasons: vec![CompletenessReason {
                        kind: ReasonKind::NotIndexed,
                        detail: "1 file not in the index".into(),
                    }],
                }),
            }),
        ),
        (
            "refused, a call site with side effects and no kind",
            format!(r#"{{"id":"src/lib.rs::plus_one","inlinable":false,"reason":"side-effect-arg","call_sites":[{{"file":"src/lib.rs","line":9,"col":44,"end_col":52,"verified":true,"side_effects":true}}],"files":[{{"file":"src/lib.rs","hash":"{H}","stale":false}}],"completeness":{{"complete":false,"reasons":[{{"kind":"not-indexed","detail":"1 file not in the index"}}]}}}}"#),
            Some(InlineCheckAnswer {
                id: "src/lib.rs::plus_one".into(),
                verdict: InlineVerdict::Refused { reason: RefusalReason::SideEffectArg },
                call_sites: vec![CallSite {
                    file: "src/lib.rs".into(),
                    line: 9,
                    col: 44,
                    end_col: 52,
                    verified: true,
                    side_effects: true,
                    kind: None,
                }],
                files: vec![FileHash { file: "src/lib.rs".into(), hash: Some(H.into()), stale: false }],
                completeness: Some(Completeness {
                    complete: false,
                    reasons: vec![CompletenessReason {
                        kind: ReasonKind::NotIndexed,
                        detail: "1 file not in the index".into(),
                    }],
                }),
            }),
        ),
        (
            "completeness absent",
            format!(r#"{{"id":"src/lib.rs::spawner","inlinable":false,"reason":"spawn","call_sites":[],"files":[{{"file":"src/lib.rs","hash":"{H}","stale":false}}]}}"#),
            Some(InlineCheckAnswer {
                id: "src/lib.rs::spawner".into(),
                verdict: InlineVerdict::Refused { reason: RefusalReason::Spawn },
                call_sites: vec![],
                files: vec![FileHash { file: "src/lib.rs".into(), hash: Some(H.into()), stale: false }],
                completeness: None,
            }),
        ),
        (
            "inlinable, a pattern parameter with name null",
            r#"{"id":"lib.rs::pat","inlinable":true,"body":"a + b","params":[{"name":null,"text":"(a, b): (i32, i32)"}],"call_sites":[],"files":[]}"#.to_string(),
            Some(InlineCheckAnswer {
                id: "lib.rs::pat".into(),
                verdict: InlineVerdict::Inlinable { body: "a + b".to_string(), params: vec![InlineParam { name: None, text: "(a, b): (i32, i32)".to_string() }] },
                call_sites: vec![],
                files: vec![],
                completeness: None,
            }),
        ),
        (
            "inlinable without body",
            r#"{"id":"src/lib.rs::plus_one","inlinable":true,"params":[],"call_sites":[],"files":[]}"#.to_string(),
            None,
        ),
    ];
    let expected = |id: &str, verdict| Some(InlineCheckAnswer {
        id: id.into(),
        verdict,
        call_sites: vec![],
        files: vec![],
        completeness: None,
    });
    for (id, receiver, wire_text, expected_text, param, body) in [
        ("counter.go::add", "c", Some("c *Counter"), "c *Counter", "x int", "c.value + x"),
        ("counter.rs::add", "self", Some("&self"), "&self", "x: i32", "self.value + x"),
        ("counter.py::add", "self", Some("self"), "self", "x", "self.value + x"),
        ("counter.swift::add", "self", None, "", "x: Int", "self.value + x"),
        ("counter.ts::add", "this", None, "", "x: number", "this.value + x"),
        ("counter.tsx::add", "this", None, "", "x: number", "this.value + x"),
    ] {
        rows.push((
            id,
            serde_json::json!({
                "id": id, "inlinable": true, "body": body,
                "params": [{"name": receiver, "text": wire_text}, {"name": "x", "text": param}],
                "call_sites": [], "files": []
            }).to_string(),
            expected(id, InlineVerdict::Inlinable {
                body: body.into(),
                params: vec![
                    InlineParam { name: Some(receiver.into()), text: expected_text.into() },
                    InlineParam { name: Some("x".into()), text: param.into() },
                ],
            }),
        ));
    }
    for id in ["counter.go::add", "counter.swift::add", "counter.ts::add", "counter.tsx::add"] {
        for reason in ["inout", "receiver", "generic", "private-name", "future-Reason"] {
            rows.push((
                reason,
                serde_json::json!({
                    "id": id, "inlinable": false, "reason": reason, "call_sites": [], "files": []
                }).to_string(),
                expected(id, InlineVerdict::Refused { reason: RefusalReason::Other(reason.into()) }),
            ));
        }
    }
    for (name, text, expected) in rows {
        match (parse_answer::<InlineCheckAnswer>(&text), expected) {
            (Ok(answer), Some(expected)) => assert_eq!(answer, expected, "row {name}"),
            (Err(TingError::Unreadable { .. }), None) => {}
            (other, expected) => panic!("row {name}: got {other:?}, expected {expected:?}"),
        }
    }
}
