use super::inline_error;
use crate::answer::{Answer, Outcome};
use refactor::{byte_column, DefinitionLines, InlineFile, InlineRequest};
use ting::{InlineVerdict, SymbolPlace};

pub(super) fn refactor_inline_request(
    place: SymbolPlace,
    language: &str,
    verdict: InlineVerdict,
    files: Vec<InlineFile>,
    definition: &[u8],
    delete: bool,
) -> Result<InlineRequest, Box<Answer>> {
    let text = String::from_utf8_lossy(definition);
    let start_line = usize::try_from(place.start_line).unwrap_or(usize::MAX);
    let end_line = usize::try_from(place.end_line).unwrap_or(usize::MAX);
    let range = refactor::symbol_lines(
        definition, start_line, end_line,
        byte_column(definition, start_line, place.start_byte),
        byte_column(definition, end_line, place.end_byte),
        language,
    ).map_err(|why| inline_error(Outcome::Refused, why.placed(&place.file)))?;
    Ok(InlineRequest {
        name: place.name,
        language: language.into(),
        verdict,
        definition_path: place.file,
        files,
        definition_source: refactor::symbol_text(&text, range),
        delete: delete.then_some(DefinitionLines {
            start_line: range.start_line,
            end_line: range.end_line,
        }),
    })
}
