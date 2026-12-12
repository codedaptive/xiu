use ting::{Completeness, ReasonKind};

pub fn name_only_alone(completeness: &Completeness) -> bool {
    !completeness.complete
        && !completeness.reasons.is_empty()
        && completeness.reasons.iter().all(|reason| reason.kind == ReasonKind::NameOnly)
}
