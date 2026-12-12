use super::{read_rename_files, RenameRequest};
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::{Verb, VerbCall};
use crate::symbol_verbs::{
    incomplete_reason, lookup_refusal, name_only_alone, resolve_symbol_place, symbol_canonical,
    unverified_places, write_symbol_batch, PartBTing,
};
use edits::{LinesChanged, TingClient};
use std::path::Path;

pub fn run_rename(
    request: &RenameRequest,
    call: &VerbCall,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    ting: &dyn TingClient,
    part_b: &dyn PartBTing,
) -> Answer {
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
        let plan = refactor::rewrite_plan(&inputs, &found.place.name, &request.new_name).map_err(|stop| {
            let reason = format!("{}:{}: {}", stop.path, stop.refusal.line, stop.refusal.reason);
            Box::new(file_answer(verb, Outcome::Refused, vec![], Some(reason)))
        })?;
        let mut writes = Vec::new();
        for ((file, (hash, chars)), rewrite) in inputs.into_iter().zip(hashes).zip(plan) {
            let lines = &rewrite.lines_changed;
            let changed = LinesChanged(lines.first().copied().zip(lines.last().copied()));
            let eol = files::detect_eol(&String::from_utf8_lossy(&file.content));
            writes.push((file.path, Some(hash), chars, rewrite.content, changed, eol));
        }
        let canonical = symbol_canonical(verb, id, &call.args);
        let mut answer = write_symbol_batch(verb, &canonical, writes, request.dry_run, repo, walls, ting)?;
        answer.unverified = unverified_places(&refs);
        Ok(answer)
    };
    run().unwrap_or_else(|answer| *answer)
}
