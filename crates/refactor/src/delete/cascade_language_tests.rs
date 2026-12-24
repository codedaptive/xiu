// codechi:test zut
use std::cell::Cell;
use std::collections::HashMap;
use super::delete_cascade_tests::Answers;
use crate::delete::{delete_cascade, Caller, CallerKind, CascadeMode, CascadeOutcome, Reachability};

#[test]
fn delete_cascade_language_rows() {
    let swift = "Sources/App/Get.swift::Get";
    let ts = "src/get.ts::Get";
    let go = "pkg/get.go::Get";
    for (case, blocked) in [("all languages removed", false), ("TypeScript caller stops Go", true)] {
        let mut b2 = HashMap::new();
        if blocked {
            b2.insert(go, Reachability {
                reached: true,
                by: vec![Caller { id: "src/get.ts::keep".into(), file: "src/get.ts".into(), line: 8, kind: CallerKind::Call }],
                from_outside: false,
            });
        }
        let answers = Answers {
            b3: HashMap::from([(1, vec![ts]), (2, vec![go])]),
            b2,
            b3_asked: Cell::new(0),
        };
        let mut calls = Vec::new();
        let result = delete_cascade(swift, CascadeMode::Apply, false, &answers, |id| {
            calls.push(id.to_string());
            Ok::<_, ()>(())
        }).unwrap();
        if blocked {
            match result {
                CascadeOutcome::Stopped { removed, at, reason } => {
                    assert_eq!(removed, vec![swift, ts], "{case}");
                    assert_eq!(at, go, "{case}");
                    assert!(reason.contains("still reached by"), "{case}");
                    assert!(reason.contains("src/get.ts::keep"), "{case}");
                    assert!(reason.contains("src/get.ts:8"), "{case}");
                }
                other => panic!("{case}: {other:?}"),
            }
            assert_eq!(calls, vec![swift, ts], "{case}");
        } else {
            assert_eq!(result, CascadeOutcome::Removed { removed: vec![swift.into(), ts.into(), go.into()] }, "{case}");
            assert_eq!(calls, vec![swift, ts, go], "{case}");
        }
    }
}
