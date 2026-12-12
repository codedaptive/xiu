use edits::LinesChanged;
use refactor::{InlineFile, InlineRewrite};

type Write = (String, Option<String>, u64, Vec<u8>, LinesChanged, files::Eol);

pub(super) fn inline_writes(files: Vec<InlineFile>, hashes: Vec<String>, plan: Vec<InlineRewrite>) -> Vec<Write> {
    let mut writes = Vec::new();
    for ((file, hash), rewrite) in files.into_iter().zip(hashes).zip(plan) {
        if file.content == rewrite.content {
            continue;
        }
        let mut lines = rewrite.lines_changed;
        if let Some(deleted) = rewrite.deleted_lines {
            lines.extend([deleted.start_line, deleted.end_line]);
        }
        let changed = LinesChanged(lines.iter().min().copied().zip(lines.iter().max().copied()));
        let old = String::from_utf8_lossy(&file.content);
        let chars = old.chars().count().try_into().unwrap_or(u64::MAX);
        writes.push((file.path, Some(hash), chars, rewrite.content, changed, files::detect_eol(&old)));
    }
    writes
}
