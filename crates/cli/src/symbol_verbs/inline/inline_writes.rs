use crate::symbol_verbs::SymbolWrite;
use edits::LinesChanged;
use refactor::{InlineFile, InlineRewrite};

pub(super) fn inline_writes(files: Vec<InlineFile>, hashes: Vec<String>, plan: Vec<InlineRewrite>) -> Vec<SymbolWrite> {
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
        let chars = edits::char_count(Some(file.content.as_slice()));
        writes.push((file.path, Some(hash), chars, rewrite.content, changed, files::detect_eol(&old)));
    }
    writes
}
