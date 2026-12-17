// codechi:test rit
use super::move_completeness;
use crate::answer::Outcome;
use ting::{Completeness, CompletenessReason, FileHash, ReasonKind, ReferencesAnswer};

#[test]
fn only_name_only_is_safe() {
    use ReasonKind::{Dynamic, NameOnly};
    for (complete, reasons, stale, expected) in [
        (true, vec![], false, None), (false, vec![NameOnly], false, None),
        (false, vec![NameOnly, Dynamic], false, Some(Outcome::Refused)),
        (false, vec![], false, Some(Outcome::Refused)), (true, vec![], true, Some(Outcome::Stale)),
    ] {
        let reasons = reasons.into_iter().map(|kind| CompletenessReason { kind, detail: "site".into() }).collect();
        let refs = ReferencesAnswer { id: "id".into(), places: vec![],
            files: vec![FileHash { file: "a".into(), hash: None, stale }], completeness: Completeness { complete, reasons } };
        assert_eq!(move_completeness(&refs).err().map(|e| e.outcome), expected, "{refs:?}");
    }
}
