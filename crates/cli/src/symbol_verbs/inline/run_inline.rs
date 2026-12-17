use super::{delete_unverified, inline_error, inline_refusal_answer, inline_ting_answer, inline_writes, read_inline_files,
    refactor_verdict, InlineRequest};
use crate::answer::{Answer, Outcome};
use crate::args::{Verb, VerbCall};
use crate::symbol_verbs::{resolve_symbol_place, source_language, symbol_canonical, write_symbol_batch, PartCTing};
use edits::TingClient;
use refactor::{plan_inline, DefinitionLines};
use std::path::Path;

pub fn run_inline(
    request: &InlineRequest,
    call: &VerbCall,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    ting: &dyn TingClient,
    part_c: &dyn PartCTing,
) -> Answer {
    let verb = Verb::Inline;
    let mut unverified = Vec::new();
    let mut run = || -> Result<Answer, Box<Answer>> {
        let place = resolve_symbol_place(verb, ting, repo, &request.symbol)?.place;
        let language = source_language(&place.file).map_err(|lang| {
            inline_error(Outcome::Unavailable, format!("not supported for {lang} yet"))
        })?;
        let c3 = inline_ting_answer(&place.id, &place.file, part_c.inline_check(repo, &place.id), &mut unverified)?;
        if request.delete {
            delete_unverified(&c3, &place.name)?;
        }
        let (files, hashes) = read_inline_files(repo, walls, kept, &place, &c3, request.delete)?;
        #[allow(clippy::needless_update)]
        let input = refactor::InlineRequest {
            name: place.name,
            language: language.into(),
            verdict: refactor_verdict(c3.verdict),
            definition_path: place.file,
            files,
            delete: request.delete.then(|| DefinitionLines {
                start_line: usize::try_from(place.start_line).unwrap_or(usize::MAX),
                end_line: usize::try_from(place.end_line).unwrap_or(usize::MAX),
            }),
            ..Default::default()
        };
        let plan = plan_inline(&input).map_err(inline_refusal_answer)?;
        let writes = inline_writes(input.files, hashes, plan);
        let canonical = symbol_canonical(verb, &place.id, &call.args);
        write_symbol_batch(verb, &canonical, writes, request.dry_run, repo, walls, ting)
    };
    let mut answer = run().unwrap_or_else(|answer| *answer);
    answer.unverified = unverified;
    answer
}
