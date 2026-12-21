use super::{read_rename_files, rewrite_refusal, RenameRequest};
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::{Verb, VerbCall};
use crate::batch_verbs::WriteScope;
use crate::symbol_verbs::{
    incomplete_reason, lookup_refusal, name_only_alone, resolve_symbol_place, symbol_canonical,
    unverified_places, write_symbol_batch, PartBTing,
};
use edits::{LinesChanged, TingClient};

pub fn run_rename(
    request: &RenameRequest,
    call: &VerbCall,
    scope: WriteScope<'_>,
    kept: &[files::Kept],
    ting: &dyn TingClient,
    part_b: &dyn PartBTing,
) -> Answer {
    let WriteScope { repo, walls, .. } = scope;
    let verb = Verb::Rename;
    let run = || -> Result<Answer, Box<Answer>> {
        let found = resolve_symbol_place(verb, ting, repo, &request.symbol)?;
        let id = &found.place.id;
        let refs = lookup_refusal(verb, id, part_b.references(repo, id))?;
        if let Some(file) = refs.files.iter().find(|f| f.stale) {
            let reason = format!("{}: Code Chi Ting's index is stale", file.file);
            return Ok(file_answer(verb, Outcome::Stale, vec![], Some(reason)));
        }
        if !name_only_alone(&refs.completeness) {
            if let Some(reason) = incomplete_reason(&refs.completeness) {
                let mut answer = file_answer(verb, Outcome::Refused, vec![], Some(reason));
                answer.unverified = unverified_places(&refs);
                return Ok(answer);
            }
        }
        let (inputs, hashes) = read_rename_files(repo, walls, kept, verb, &refs)?;
        let plan = refactor::rewrite_plan(&inputs, &found.place.name, &request.new_name)
            .map_err(|stop| rewrite_refusal(verb, &stop))?;
        let mut writes = Vec::new();
        for ((file, (hash, chars)), rewrite) in inputs.into_iter().zip(hashes).zip(plan) {
            let lines = &rewrite.lines_changed;
            let changed = LinesChanged(lines.first().copied().zip(lines.last().copied()));
            let eol = files::detect_eol(&String::from_utf8_lossy(&file.content));
            writes.push((file.path, Some(hash), chars, rewrite.content, changed, eol));
        }
        let canonical = symbol_canonical(verb, id, &call.args);
        let mut answer = write_symbol_batch(verb, &canonical, writes, request.dry_run, scope, ting)?;
        answer.unverified = unverified_places(&refs);
        Ok(answer)
    };
    run().unwrap_or_else(|answer| *answer)
}
