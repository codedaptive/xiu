use super::{move_error, path_use, top_level, MoveAnswers};
use crate::answer::{Answer, Outcome};
use std::collections::{BTreeMap, HashSet};
use ting::{PlaceKind, ReferencesAnswer};

pub(super) fn check_move_places(
    answers: &MoveAnswers<'_>, refs: &ReferencesAnswer, files: &BTreeMap<String, String>,
    moved: &[&str], start: usize, words: &HashSet<&str>,
) -> Result<(), Box<Answer>> {
    for place in refs.places.iter().filter(|p| p.verified && p.kind == PlaceKind::Use) {
        let reason = match path_use(&files[&place.file], place) {
            Some(false) => continue,
            Some(true) => "cannot rewrite a qualified use",
            None => "invalid reference span",
        };
        return Err(move_error(Outcome::Refused, format!("{}:{}: {reason}", place.file, place.line)));
    }
    let source = answers.source;
    for item in &answers.symbols[&source.file] {
        if item.id == source.id || !top_level(&source.file, item) { continue; }
        if (u32::try_from(start).unwrap_or(u32::MAX)..=source.end_line).contains(&item.start_line) { continue; }
        if words.contains(item.name.as_str()) {
            return Err(move_error(Outcome::Refused, format!("{}:{}: moved text uses {}",
                source.file, item.start_line, item.name)));
        }
    }
    if answers.language == "rust" && !visible(moved, source.start_line, start) {
        if let Some(place) = refs.places.iter().find(|p| p.kind != PlaceKind::Definition && p.file != answers.target) {
            return Err(move_error(Outcome::Refused, format!("{}:{}: move would hide {}",
                place.file, place.line, source.name)));
        }
    }
    Ok(())
}

fn visible(moved: &[&str], start_line: u32, start: usize) -> bool {
    moved.get(usize::try_from(start_line).unwrap_or(usize::MAX).saturating_sub(start))
        .map(|line| skip_attributes(line.trim_start()))
        .is_some_and(|s| s.starts_with("pub ") || s.starts_with("pub(crate)"))
}

fn skip_attributes(mut s: &str) -> &str {
    while let Some(rest) = s.strip_prefix("#[") {
        match attribute_end(rest) {
            Some(end) => s = rest[end..].trim_start(),
            None => return s,
        }
    }
    s
}

fn attribute_end(s: &str) -> Option<usize> {
    let text = s.as_bytes();
    let (mut depth, mut i) = (1usize, 0);
    while let Some(&byte) = text.get(i) {
        match byte {
            b'[' => depth += 1,
            b']' if depth == 1 => return Some(i + 1),
            b']' => depth -= 1,
            b'"' => i = quoted_end(text, i + 1)?,
            b'\'' => i = character_end(text, i).unwrap_or(i),
            b'r' | b'b' => i = raw_end(text, i)?,
            _ => {}
        }
        i += 1;
    }
    None
}

fn quoted_end(text: &[u8], mut i: usize) -> Option<usize> {
    while let Some(&byte) = text.get(i) {
        match byte {
            b'"' => return Some(i),
            b'\\' => i += 2,
            _ => i += 1,
        }
    }
    None
}

fn raw_end(text: &[u8], i: usize) -> Option<usize> {
    if i > 0 && matches!(text[i - 1], b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | 128..) {
        return Some(i);
    }
    let r = i + usize::from(text[i] == b'b');
    if text.get(r) != Some(&b'r') { return Some(i); }
    let hashes = text[r + 1..].iter().take_while(|b| **b == b'#').count();
    let quote = r + 1 + hashes;
    if text.get(quote) != Some(&b'"') { return Some(i); }
    text[quote + 1..].windows(hashes + 1)
        .position(|w| w[0] == b'"' && w[1..] == text[r + 1..quote])
        .map(|offset| quote + 1 + offset + hashes)
}

fn character_end(text: &[u8], i: usize) -> Option<usize> {
    let body = &text[i + 1..];
    let len = match body {
        [b'\\', b'u', b'{', ..] => body.iter().position(|b| *b == b'}')? + 1,
        [b'\\', b'x', ..] => 4,
        [b'\\', ..] => 2,
        [b'\'' | b'\n' | b'\r', ..] | [] => return None,
        [0xc2..=0xdf, ..] => 2,
        [0xe0..=0xef, ..] => 3,
        [0xf0..=0xf4, ..] => 4,
        _ => 1,
    };
    (body.get(len) == Some(&b'\'')).then_some(i + 1 + len)
}
