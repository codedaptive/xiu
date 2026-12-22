use crate::plan_draft::PlanDraft;
use crate::plan_skeleton::plan_skeleton;
use crate::{line_span, BaseHash, FileRefusal, PlannedWrite, TingClient, WriteRequest};
use std::path::Path;

pub fn plan_write<T: TingClient + ?Sized>(
    repo: &Path,
    path: &str,
    request: &WriteRequest,
    current: Option<&[u8]>,
    ting: &T,
) -> Result<PlannedWrite, FileRefusal> {
    plan_skeleton(ting, repo, path, request.base_hash.as_ref(), current, |_| {
        let own_text = current.and_then(|bytes| std::str::from_utf8(bytes).ok()).filter(|text| text.contains('\n'));
        let content = match own_text {
            Some(text) => files::to_eol(&request.content, files::detect_eol(text)),
            None => request.content.clone(),
        };
        Ok(PlanDraft {
            lines_changed: line_span(&content, 0, content.len()),
            eol: files::detect_eol(&content),
            new_text: content,
            create: matches!(request.base_hash, Some(BaseHash::Absent)),
        })
    })
}
