use super::move_error;
use crate::answer::{Answer, Outcome, RefusalKind};
use refactor::{MoveOutcome, MoveRefusal, MoveRefusalKind, TsPolicy};

pub(super) fn move_refusal(error: MoveRefusal) -> Box<Answer> {
    let outcome = match error.outcome {
        MoveOutcome::Refused => Outcome::Refused,
        MoveOutcome::Unavailable => Outcome::Unavailable,
    };
    let key = error.policy.map(|policy| match policy {
        TsPolicy::Alias => "ts_allow_aliases",
        TsPolicy::ReExport => "ts_allow_reexports",
        TsPolicy::TypeImport => "ts_allow_type_imports",
    });
    let reason = match key {
        Some(key) => format!("{}; set {key} = true in ~/.config/ccxiu/config.toml", error.reason),
        None => error.reason,
    };
    let mut answer = move_error(outcome, reason);
    answer.kind = error.kind.map(|kind| match kind {
        MoveRefusalKind::TargetRefused => RefusalKind::TargetRefused,
        MoveRefusalKind::ImportRefused => RefusalKind::ImportRefused,
    });
    answer
}
