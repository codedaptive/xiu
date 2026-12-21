// codechi:test zut
use crate::{check_base_hash, BaseHash, GuardDecision};

// (base_hash, current_hash, expected variant, tokens the reason must carry)
type Row<'a> = (Option<BaseHash>, Option<&'a str>, &'a str, &'a [&'a str]);

#[test]
fn check_base_hash_decides_per_contract() {
    let hash = |h: &str| Some(BaseHash::Hash(h.to_string()));
    let rows: [Row; 7] = [
        (None, Some("aa11"), "proceed", &[]),
        (None, None, "proceed", &[]),
        (hash("aa11"), Some("aa11"), "proceed", &[]),
        (hash("aa11"), Some("bb22"), "stale", &["aa11", "bb22"]),
        (hash("aa11"), None, "stale", &["aa11", "does not exist"]),
        (Some(BaseHash::Absent), None, "proceed", &[]),
        (Some(BaseHash::Absent), Some("bb22"), "refused", &["already exists"]),
    ];
    for (base_hash, current, want, tokens) in rows {
        let decision = check_base_hash(base_hash.as_ref(), current);
        let (kind, reason) = match &decision {
            GuardDecision::Proceed => ("proceed", ""),
            GuardDecision::Stale { reason } => ("stale", reason.as_str()),
            GuardDecision::Refused { reason } => ("refused", reason.as_str()),
        };
        assert_eq!(kind, want, "{base_hash:?} {current:?}");
        for token in tokens {
            assert!(reason.contains(token), "{reason:?} lacks {token:?}");
        }
    }
}
