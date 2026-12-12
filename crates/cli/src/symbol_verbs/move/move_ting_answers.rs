use super::{move_error, MoveAnswers};
use crate::answer::{Answer, Outcome};
use crate::args::Verb;
use crate::symbol_verbs::{lookup_refusal, PartCTing};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use ting::{FileHash, ImportsAnswer, Lookup, ModulePathAnswer, PlaceKind, ReferencesAnswer, SymbolPlace, SymbolsInAnswer};

pub(super) fn move_ting_answers<'a>(
    repo: &Path, ting: &dyn PartCTing, source: &'a SymbolPlace, target: &'a str,
    language: &'static str, refs: &ReferencesAnswer,
) -> Result<MoveAnswers<'a>, Box<Answer>> {
    let importers: BTreeSet<_> = refs.places.iter()
        .filter(|p| p.verified && matches!(p.kind, PlaceKind::Use | PlaceKind::Import))
        .map(|p| p.file.clone()).collect();
    let mut modules = BTreeMap::new();
    for file in [&*source.file, target].into_iter().chain(importers.iter().map(String::as_str)) {
        if modules.contains_key(file) { continue; }
        let reply = ting.module_path(repo, file, language).map(Lookup::Answered);
        let module = match lookup_refusal(Verb::Move, file, reply)? {
            ModulePathAnswer::Found(module) => module,
            ModulePathAnswer::NotFound { message, .. } => return Err(move_error(Outcome::Refused, message)),
            ModulePathAnswer::Unsupported { reason } => return Err(move_error(Outcome::Unavailable, reason)),
        };
        check_stale(module.files.as_deref())?;
        modules.insert(file.to_owned(), module);
    }
    let mut answers = MoveAnswers {
        source, target, language, importers, modules, imports: BTreeMap::new(), symbols: BTreeMap::new(),
    };
    collect_imports(repo, ting, &mut answers)?;
    for file in [&*source.file, target] {
        if !answers.imports.contains_key(file) { continue; }
        let reply = ting.symbols_in(repo, file).map(Lookup::Answered);
        match lookup_refusal(Verb::Move, file, reply)? {
            SymbolsInAnswer::Found(found) => {
                if Some(&found.hash) != answers.modules[file].hash.as_ref() { return Err(stale(file)); }
                answers.symbols.insert(file.into(), found.symbols);
            }
            SymbolsInAnswer::Stale { .. } => return Err(stale(file)),
            SymbolsInAnswer::NotFound { message } => return Err(move_error(Outcome::Refused, message)),
        }
    }
    Ok(answers)
}

fn collect_imports(repo: &Path, ting: &dyn PartCTing, a: &mut MoveAnswers<'_>) -> Result<(), Box<Answer>> {
    let existing = a.modules[a.target].hash.is_some().then_some(a.target);
    let files = std::iter::once(a.source.file.as_str()).chain(a.importers.iter().map(String::as_str));
    for file in files.chain(existing) {
        if a.imports.contains_key(file) { continue; }
        let reply = ting.imports(repo, file).map(Lookup::Answered);
        let found = match lookup_refusal(Verb::Move, file, reply)? {
            ImportsAnswer::Found(found) => found,
            ImportsAnswer::Stale { file, .. } => return Err(stale(&file)),
            ImportsAnswer::NotFound { message, .. } => return Err(move_error(Outcome::Refused, message)),
            ImportsAnswer::Unsupported { reason } => return Err(move_error(Outcome::Unavailable, reason)),
        };
        check_stale(found.files.as_deref())?;
        if found.hash.is_none() || found.hash != a.modules[file].hash { return Err(stale(file)); }
        a.imports.insert(file.into(), found.imports);
    }
    Ok(())
}

fn stale(file: &str) -> Box<Answer> {
    move_error(Outcome::Stale, format!("{file}: stale hash"))
}

fn check_stale(files: Option<&[FileHash]>) -> Result<(), Box<Answer>> {
    if let Some(file) = files.unwrap_or_default().iter().find(|f| f.stale) {
        return Err(stale(&file.file));
    }
    Ok(())
}
