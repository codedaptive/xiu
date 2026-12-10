use super::pass_guard::pass_guard;
use super::{char_count, PlannedWrite, Refusal};
use crate::eol_label;
use edits::{BaseHash, EditFileRequest, FileEntry, Outcome};

/// Works out an `edit-file` change on the file's current bytes (`None` when it is missing), writing nothing.
/// In order: the hash guard (so a base_hash on a missing file is stale); a missing file is refused; bytes that are
/// not UTF-8 are refused; `old_string` and `new_string` are put in the file's own line ending and matched exactly.
/// `path` is the path as the answer names it.
pub fn plan_edit_file(
    path: &str,
    request: &EditFileRequest,
    current: Option<&[u8]>,
) -> Result<PlannedWrite, Refusal> {
    let current_hash = current.map(files::hash_bytes);
    let base_hash = request.base_hash.clone().map(BaseHash::Hash);
    pass_guard(edits::check_base_hash(base_hash.as_ref(), current_hash.as_deref()))?;
    let (Some(bytes), Some(old_hash)) = (current, current_hash) else {
        return Err(refused(format!(
            "{path} does not exist; edit-file changes an existing file, use write to create one."
        )));
    };
    let text = std::str::from_utf8(bytes)
        .map_err(|_| refused(format!("{path} is not UTF-8 text, so edit-file cannot match text in it.")))?;
    let eol = files::detect_eol(text);
    let plan = edits::plan_string_edit(
        text,
        &files::to_eol(&request.old_string, eol),
        &files::to_eol(&request.new_string, eol),
        request.replace_all,
    )
    .map_err(|refusal| refused(refusal.to_string()))?;
    let new_bytes = plan.new_text.into_bytes();
    Ok(PlannedWrite {
        entry: FileEntry {
            path: path.to_string(),
            old_hash: Some(old_hash),
            new_hash: Some(files::hash_bytes(&new_bytes)),
            lines_changed: plan.lines_changed,
            eol: eol_label(eol),
        },
        bytes: new_bytes,
        old_chars: char_count(current),
        create: false,
    })
}

fn refused(reason: String) -> Refusal {
    Refusal { outcome: Outcome::Refused, reason }
}
