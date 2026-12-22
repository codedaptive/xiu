use super::{move_completeness, move_error, move_ting_answers, plan_move_files, read_move_files, MoveRequest};
use crate::answer::{Answer, Outcome};
use crate::args::{Verb, VerbCall};
use crate::batch_verbs::WriteScope;
use crate::symbol_verbs::unverified_places;
use crate::symbol_verbs::{lookup_refusal, resolve_symbol_place, source_language, symbol_canonical,
    write_symbol_batch, PartBTing, PartCTing};
use crate::file_verbs::{normalise_repo_path, slashed_path};
use edits::TingClient;
use std::path::Path;

pub fn run_move(
    request: &MoveRequest,
    call: &VerbCall,
    scope: WriteScope<'_>,
    kept: &[files::Kept],
    ting: &dyn TingClient,
    parts: (&dyn PartBTing, &dyn PartCTing),
) -> Answer {
    let WriteScope { repo, walls, .. } = scope;
    let verb = Verb::Move;
    let mut unverified = Vec::new();
    let mut run = || -> Result<Answer, Box<Answer>> {
        let path = normalise_repo_path(&request.target_path).map_err(|reason| move_error(Outcome::Refused, reason))?;
        let target = slashed_path(&path);
        let found = resolve_symbol_place(verb, ting, repo, &request.symbol)?;
        let source = &found.place;
        let language = source_language(&source.file).map_err(|lang| {
            move_error(Outcome::Unavailable, format!("not supported for {lang} yet"))
        })?;
        if source_language(&target) != Ok(language) {
            return Err(move_error(Outcome::Refused, format!("{target}: expected a {language} file")));
        }
        if path == Path::new(&source.file) {
            return Err(move_error(Outcome::Refused, format!("{target}: already the symbol's file")));
        }
        let refs = lookup_refusal(verb, &source.id, parts.0.references(repo, &source.id))?;
        unverified = unverified_places(&refs);
        move_completeness(&refs)?;
        let answers = move_ting_answers(repo, parts.1, source, &target, language, &refs)?;
        let files = read_move_files(repo, walls, kept, &answers, &refs)?;
        let writes = plan_move_files(&files, &answers, &refs)?;
        let canonical = symbol_canonical(verb, &source.id, &call.args);
        write_symbol_batch(verb, &canonical, writes, request.dry_run, scope, ting)
    };
    let mut answer = run().unwrap_or_else(|answer| *answer);
    answer.unverified = unverified;
    answer
}
