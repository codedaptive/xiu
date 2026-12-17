// codechi:test rit
use super::name_only_alone;
use ting::{Completeness, CompletenessReason, ReasonKind};

#[test]
fn name_only_alone_rows() {
    use ReasonKind::{Dynamic, NameOnly, Other};
    for (complete, kinds, expected) in [
        (true, vec![NameOnly], false),
        (false, vec![NameOnly], true),
        (false, vec![NameOnly, NameOnly], true),
        (false, vec![NameOnly, Dynamic], false),
        (false, vec![], false),
        (false, vec![Other("x".into())], false),
    ] {
        let reasons = kinds.into_iter().map(|kind| CompletenessReason { kind, detail: "site".into() }).collect();
        let completeness = Completeness { complete, reasons };
        assert_eq!(name_only_alone(&completeness), expected, "{completeness:?}");
    }
}
