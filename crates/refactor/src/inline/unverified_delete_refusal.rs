use crate::line_of::line_of;
use super::{InlineRefusal, InlineRefusalKind, InlineRequest};

pub(super) fn unverified_delete_refusal(request: &InlineRequest) -> Option<InlineRefusal> {
    request.delete?;
    request.files.iter().find_map(|file| {
        let call = file.calls.iter().filter(|call| !call.verified).min_by_key(|call| call.start_byte)?;
        let line = line_of(&file.content, call.start_byte);
        Some(InlineRefusal {
            kind: InlineRefusalKind::Refused,
            path: Some(file.path.clone()),
            line: Some(line),
            reason: format!("the call at {} line {line} is unverified, so `{}` cannot be deleted", file.path, request.name),
        })
    })
}
