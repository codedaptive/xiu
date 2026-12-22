use super::{inline_error, refactor_verdict};
use crate::answer::{Answer, Outcome};
use crate::symbol_verbs::lines_refusal;
use refactor::{DefinitionLines, InlineFile, InlineRequest};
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
    let range = refactor::symbol_lines(
        &text,
        usize::try_from(place.start_line).unwrap_or(usize::MAX),
        usize::try_from(place.end_line).unwrap_or(usize::MAX),
        language,
    ).map_err(|why| inline_error(Outcome::Refused, lines_refusal(&place.file, &why)))?;
    Ok(InlineRequest {
        name: place.name,
        language: language.into(),
        verdict: refactor_verdict(verdict),
        definition_path: place.file,
        files,
        definition_source: text.split_inclusive('\n').take(range.end_line).skip(range.start_line - 1).collect(),
        delete: delete.then_some(DefinitionLines {
            start_line: range.start_line,
            end_line: range.end_line,
        }),
    })
}
