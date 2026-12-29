// codechi:test zut
use super::move_refusal;
use crate::answer::{Outcome, RefusalKind};
use refactor::{MoveOutcome, MoveRefusal, MoveRefusalKind, TsPolicy};

#[test]
fn ts_policy_advice_follows_typed_policy() {
    for (policy, reason, key) in [
        (Some(TsPolicy::Alias), "a.ts: line 2: re-export disabled", Some("ts_allow_aliases")),
        (Some(TsPolicy::ReExport), "a.ts: type import disabled", Some("ts_allow_reexports")),
        (Some(TsPolicy::TypeImport), "a.ts: line 2: alias disabled", Some("ts_allow_type_imports")),
        (None, "a.ts: line 2: alias disabled", None),
    ] {
        let answer = move_refusal(MoveRefusal {
            outcome: MoveOutcome::Refused, kind: Some(MoveRefusalKind::ImportRefused),
            policy, reason: reason.into(),
        });
        let expected = key.map_or(reason.to_string(), |key| {
            format!("{reason}; set {key} = true in ~/.config/ccxiu/config.toml")
        });
        assert_eq!(
            (answer.outcome, answer.kind, answer.reason),
            (Outcome::Refused, Some(RefusalKind::ImportRefused), Some(expected)),
            "{policy:?}",
        );
    }
}
