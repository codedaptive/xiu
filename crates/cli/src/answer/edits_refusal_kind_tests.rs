// codechi:test zut
use super::{edits_refusal_kind, RefusalKind};
use edits::{PlanRefusal, SymbolRefusal};

#[test]
fn only_exact_edits_reasons_identify_a_kind() {
    for (reason, kind) in [
        (PlanRefusal::NotFound.to_string(), RefusalKind::OldTextNotFound),
        (PlanRefusal::EmptyOldString.to_string(), RefusalKind::OldTextEmpty),
        (PlanRefusal::Ambiguous { count: 27 }.to_string(), RefusalKind::OldTextAmbiguous),
        (SymbolRefusal::OldSourceNotFound.to_string(), RefusalKind::OldSourceNotFound),
        ("old_string was found 27 times".into(), RefusalKind::Other),
        ("old_string was not found".into(), RefusalKind::Other),
        (format!("{} extra", PlanRefusal::Ambiguous { count: 2 }), RefusalKind::Other),
    ] {
        assert_eq!(edits_refusal_kind(&reason), kind, "{reason}");
    }
}
