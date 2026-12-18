use super::RefusalKind;
use edits::{PlanRefusal, SymbolRefusal};

pub fn edits_refusal_kind(reason: &str) -> RefusalKind {
    if reason == PlanRefusal::NotFound.to_string() {
        return RefusalKind::OldTextNotFound;
    }
    if reason == PlanRefusal::EmptyOldString.to_string() {
        return RefusalKind::OldTextEmpty;
    }
    if reason == SymbolRefusal::OldSourceNotFound.to_string() {
        return RefusalKind::OldSourceNotFound;
    }
    let count = reason.split(|c: char| !c.is_ascii_digit()).find(|s| !s.is_empty()).and_then(|s| s.parse().ok());
    match count {
        Some(count) if reason == (PlanRefusal::Ambiguous { count }).to_string() => RefusalKind::OldTextAmbiguous,
        _ => RefusalKind::Other,
    }
}
