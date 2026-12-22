use crate::pass_guard::pass_guard;
use crate::plan_draft::PlanDraft;
use crate::{char_count, check_base_hash, parse_gate, BaseHash, FileEntry, FileRefusal, PlannedWrite, TingClient};
use std::path::Path;

pub(crate) fn plan_skeleton<E: From<FileRefusal>, T: TingClient + ?Sized>(
    ting: &T,
    repo: &Path,
    path: &str,
    base_hash: Option<&BaseHash>,
    current: Option<&[u8]>,
    draft: impl FnOnce(Option<&str>) -> Result<PlanDraft, E>,
) -> Result<PlannedWrite, E> {
    let current_hash = current.map(files::hash_bytes);
    pass_guard(check_base_hash(base_hash, current_hash.as_deref()))?;
    let PlanDraft { new_text, lines_changed, eol, create } = draft(current_hash.as_deref())?;
    let bytes = new_text.into_bytes();
    let note = parse_gate(ting, repo, path, &bytes)?;
    Ok(PlannedWrite {
        entry: FileEntry {
            path: path.to_string(),
            old_hash: current_hash,
            new_hash: Some(files::hash_bytes(&bytes)),
            lines_changed,
            eol,
        },
        bytes,
        old_chars: char_count(current),
        create,
        note,
    })
}
