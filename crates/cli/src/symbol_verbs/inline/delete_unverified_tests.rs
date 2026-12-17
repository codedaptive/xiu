// codechi:test rit
use super::delete_unverified;
use crate::answer::Outcome;
use ting::{CallSite, InlineCheckAnswer, InlineVerdict};

#[test]
fn inline_delete_unverified_refuses_the_first_unverified_site() {
    let site = |file: &str, line, verified| CallSite {
        file: file.into(), line, col: 0, end_col: 1, verified, side_effects: false, kind: None,
    };
    let reason = "the call at z.rs line 7 is unverified, so `f` cannot be deleted";
    for (call_sites, expected) in [
        (vec![site("x.rs", 1, true)], None),
        (vec![site("x.rs", 1, true), site("z.rs", 7, false)], Some(reason)),
        (vec![site("z.rs", 7, false), site("a.rs", 2, false)], Some(reason)),
    ] {
        let answer = InlineCheckAnswer {
            id: "f".into(), files: vec![], completeness: None, call_sites,
            verdict: InlineVerdict::Inlinable { body: "1".into(), params: vec![] },
        };
        let result = delete_unverified(&answer, "f");
        match expected {
            None => assert!(result.is_ok()),
            Some(text) => {
                let refusal = result.unwrap_err();
                assert_eq!(refusal.outcome, Outcome::Refused);
                assert_eq!(refusal.reason.as_deref(), Some(text));
            }
        }
    }
}
