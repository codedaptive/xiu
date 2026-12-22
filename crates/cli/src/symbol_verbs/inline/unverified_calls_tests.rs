// codechi:test rit
use super::unverified_calls;
use crate::answer::Unverified;
use ting::{CallSite, InlineCheckAnswer, InlineVerdict, RefusalReason};

#[test]
fn unverified_calls_keeps_only_unverified_in_ting_order() {
    let site = |file: &str, line, col, verified| CallSite {
        file: file.into(), line, col, end_col: col + 1, verified, side_effects: false, kind: None,
    };
    let got = unverified_calls(&InlineCheckAnswer {
        id: "f".into(), files: vec![], completeness: None,
        verdict: InlineVerdict::Refused { reason: RefusalReason::Spawn },
        call_sites: vec![site("z.rs", 3, 0, false), site("z.rs", 5, 4, true), site("a.rs", 1, 7, false)],
    });
    assert_eq!(got, vec![
        Unverified { file: "z.rs".into(), line: 3, column: 0 },
        Unverified { file: "a.rs".into(), line: 1, column: 7 },
    ]);
}
