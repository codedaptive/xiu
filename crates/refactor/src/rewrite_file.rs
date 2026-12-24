use crate::dollar_language::dollar_language;
use crate::file_rewrite::FileRewrite;
use crate::line_of::line_of;
use crate::matches_whole_name::matches_whole_name;
use crate::order_places::order_places;
use crate::place::Place;
use ting::PlaceKind;
use crate::refusal::Refusal;
use crate::rename_test_name::rename_test_name;

pub fn rewrite_file(
    content: &[u8],
    old_name: &str,
    new_name: &str,
    places: &[Place],
    language: &str,
) -> Result<FileRewrite, Refusal> {
    let mut rewrite =
        FileRewrite { content: Vec::with_capacity(content.len()), lines_changed: Vec::new(), unverified: Vec::new() };
    let dollar = dollar_language(language);
    let mut copied = 0;
    for place in order_places(content, places)? {
        let Some(text) = replacement(content, old_name, new_name, place, dollar)? else {
            rewrite.unverified.push(place);
            continue;
        };
        rewrite.content.extend_from_slice(&content[copied..place.start_byte]);
        rewrite.content.extend_from_slice(text.as_bytes());
        copied = place.end_byte;
        rewrite.lines_changed.extend(line_of(content, place.start_byte)..=line_of(content, place.end_byte - 1));
    }
    rewrite.content.extend_from_slice(&content[copied..]);
    rewrite.lines_changed.dedup();
    Ok(rewrite)
}

fn replacement(
    content: &[u8],
    old_name: &str,
    new_name: &str,
    place: Place,
    dollar: bool,
) -> Result<Option<String>, Refusal> {
    let span = &content[place.start_byte..place.end_byte];
    let refuse = |reason: fn(usize, &str) -> String| {
        let line = line_of(content, place.start_byte);
        Err(Refusal { place, line, reason: reason(line, old_name) })
    };
    match (place.kind, place.verified) {
        (PlaceKind::TestName, _) => {
            match std::str::from_utf8(span).ok().and_then(|name| rename_test_name(name, old_name, new_name)) {
                Some(renamed) => Ok(Some(renamed)),
                None => refuse(|line, old| {
                    format!("the test name at line {line} does not contain `{old}` as a whole word")
                }),
            }
        }
        (_, false) => Ok(None),
        _ if matches_whole_name(content, place.start_byte, place.end_byte, old_name, dollar) => {
            Ok(Some(new_name.to_string()))
        }
        _ => refuse(|line, old| format!("the target text at line {line} is not `{old}`")),
    }
}
