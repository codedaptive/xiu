use ting::{Completeness, ReasonKind};

pub fn incomplete_reason(completeness: &Completeness) -> Option<String> {
    if completeness.complete {
        return None;
    }
    let mut reason = String::from("Code Chi Ting's answer is incomplete");
    for (i, item) in completeness.reasons.iter().enumerate() {
        let kind = match &item.kind {
            ReasonKind::NotIndexed => "not-indexed",
            ReasonKind::Unresolved => "unresolved",
            ReasonKind::NameOnly => "name-only",
            ReasonKind::Dynamic => "dynamic",
            ReasonKind::Stale => "stale",
            ReasonKind::Other(text) => text,
        };
        reason.push_str(if i == 0 { ": " } else { "; " });
        reason.push_str(&format!("{kind}: {}", item.detail));
    }
    Some(reason + ", so nothing was changed.")
}
