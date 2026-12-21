use super::{delete_unverified, inline_error, inline_refusal_answer, inline_ting_answer, inline_writes, read_inline_files,
    refactor_inline_request, InlineRequest};
use crate::answer::{Answer, Outcome};
use crate::args::{Verb, VerbCall};
use crate::batch_verbs::WriteScope;
use crate::symbol_verbs::{resolve_symbol_place, source_language, symbol_canonical, write_symbol_batch, PartCTing};
use edits::TingClient;
use refactor::plan_inline;

pub fn run_inline(
    request: &InlineRequest,
    call: &VerbCall,
    scope: WriteScope<'_>,
    kept: &[files::Kept],
    ting: &dyn TingClient,
    part_c: &dyn PartCTing,
) -> Answer {
    let WriteScope { repo, walls, .. } = scope;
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
        let (files, hashes, definition) = read_inline_files(repo, walls, kept, &place, &c3, request.delete)?;
        let canonical = symbol_canonical(verb, &place.id, &call.args);
        let input = refactor_inline_request(place, language, c3.verdict, files, &definition, request.delete)?;
        let plan = plan_inline(&input).map_err(inline_refusal_answer)?;
        let writes = inline_writes(input.files, hashes, plan);
        write_symbol_batch(verb, &canonical, writes, request.dry_run, scope, ting)
    };
    let mut answer = run().unwrap_or_else(|answer| *answer);
    answer.unverified = unverified;
    answer
}
