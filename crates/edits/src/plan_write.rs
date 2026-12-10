use crate::char_count::char_count;
use crate::eol_label::eol_label;
use crate::parse_gate::parse_gate;
use crate::pass_guard::pass_guard;
use crate::{check_base_hash, line_span, BaseHash, FileEntry, FileRefusal, PlannedWrite, TingClient, WriteRequest};
use std::path::Path;

/// Works out a `write` on the file's current bytes (`None` when it is missing), writing nothing. The hash guard
/// comes first. Over an existing UTF-8 file that holds a line break the content takes the file's own line ending;
/// otherwise (no file, bytes that are not UTF-8, or a file with no line break and so no ending of its own) it is
/// written as given. The entry's `eol` is the ending of what is written and its `lines_changed` covers the whole
/// new file (`[]` when it is empty). With base_hash `absent` the write must create the file. Then the parse check
/// on the new bytes, whose note, when it was not run, rides in the plan. `path` is the repo-relative path as the
/// answer names it.
pub fn plan_write(
    repo: &Path,
    path: &str,
    request: &WriteRequest,
    current: Option<&[u8]>,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, FileRefusal> {
    let current_hash = current.map(files::hash_bytes);
    pass_guard(check_base_hash(request.base_hash.as_ref(), current_hash.as_deref()))?;
    let own_text = current.and_then(|bytes| std::str::from_utf8(bytes).ok()).filter(|text| text.contains('\n'));
    let content = match own_text {
        Some(text) => files::to_eol(&request.content, files::detect_eol(text)),
        None => request.content.clone(),
    };
    let note = parse_gate(ting, repo, path, content.as_bytes())?;
    let entry = FileEntry {
        path: path.to_string(),
        old_hash: current_hash,
        new_hash: Some(files::hash_bytes(content.as_bytes())),
        lines_changed: line_span(&content, 0, content.len()),
        eol: eol_label(files::detect_eol(&content)),
    };
    Ok(PlannedWrite {
        entry,
        bytes: content.into_bytes(),
        old_chars: char_count(current),
        create: matches!(request.base_hash, Some(BaseHash::Absent)),
        note,
    })
}
