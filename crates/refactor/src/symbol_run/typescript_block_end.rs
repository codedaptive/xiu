use crate::comment_end::comment_end;
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::unclosed::Unclosed;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BlockEnd {
    Doc { first: usize },
    DocAfterCode,
    Several,
}

pub(crate) fn typescript_block_end(lines: &[&str], line: usize) -> Option<BlockEnd> {
    let text = lines[line - 1].trim().as_bytes();
    if !text.ends_with(b"*/") {
        return None;
    }
    let mut at = 0;
    while at < text.len() {
        at = match lexeme_at(text, at, Language::TypeScript) {
            Err(Unclosed::Literal) | Ok(Some(Lexeme::LineComment(_))) => return multiline(&lines[..line]),
            Err(Unclosed::BlockComment(_)) => return None,
            Ok(Some(Lexeme::BlockComment(end))) if end == text.len() => {
                return is_doc(&text[at..]).then_some(if at == 0 {
                    BlockEnd::Doc { first: line }
                } else {
                    BlockEnd::DocAfterCode
                });
            }
            Ok(Some(Lexeme::Literal(end) | Lexeme::BlockComment(end))) => end,
            Ok(None) if text[at..].starts_with(b"*/") => {
                if at + 2 != text.len() { return Some(BlockEnd::Several); }
                return multiline(&lines[..line]).or(Some(BlockEnd::Several));
            }
            Ok(None) => at + 1,
        };
    }
    None
}

fn is_doc(text: &[u8]) -> bool {
    text.starts_with(b"/**") && !text.starts_with(b"/**/")
}

fn ends_open(text: &[u8]) -> bool {
    let mut at = 0;
    while at < text.len() {
        at = match lexeme_at(text, at, Language::TypeScript) {
            Err(_) => return true,
            Ok(Some(Lexeme::LineComment(_))) => return false,
            Ok(Some(Lexeme::Literal(end) | Lexeme::BlockComment(end))) => end,
            Ok(None) => at + 1,
        };
    }
    false
}

fn multiline(lines: &[&str]) -> Option<BlockEnd> {
    let above = &lines[..lines.len() - 1];
    let start = above.iter().rposition(|s| s.trim_start().starts_with("/*"))?;
    if !ends_open(lines[start].trim_start().as_bytes()) {
        return None;
    }
    let joined = lines[start..].join("\n");
    let text = joined.trim().as_bytes();
    if is_doc(text) && comment_end(&text[2..]) == Some(text.len() - 2) {
        return Some(BlockEnd::Doc { first: start + 1 });
    }
    Some(BlockEnd::Several)
}
