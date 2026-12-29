use super::{stale, MoveAnswers, MoveFiles};
use crate::answer::Answer;
use crate::args::Verb;
use crate::symbol_verbs::{lookup_refusal, name_only_alone};
use std::collections::{BTreeMap, BTreeSet};
use ting::{Lookup, PlaceKind, ReferencesAnswer, SymbolAnswer};

pub(super) fn swift_move_evidence(
    files: &MoveFiles<'_>, a: &MoveAnswers<'_>, ting: &dyn ting::Ting,
) -> Result<Vec<ReferencesAnswer>, Box<Answer>> {
    let mut ids = BTreeMap::new();
    for (name, mut found) in candidates(files, a) {
        if found.len() < 2 {
            found.extend(named_ids(files, ting, name)?);
        }
        ids.extend(found.into_iter().map(|id| (id, name)));
    }
    ids.remove(&a.source.id);
    let mut unresolved = BTreeSet::new();
    let mut answers = Vec::new();
    for (id, name) in ids {
        match evidence(files, ting, &id)? {
            Some(refs) => answers.push((name, refs)),
            None => { unresolved.insert(name); }
        }
    }
    let target = files.contents.contains_key(a.target).then_some(a.target);
    Ok(answers.into_iter().map(|(name, mut refs)| {
        for place in &mut refs.places {
            if place.kind == PlaceKind::Definition {
                place.verified &= !unresolved.contains(name)
                    && (place.file == a.source.file || Some(place.file.as_str()) == target);
            }
        }
        refs
    }).collect())
}

fn candidates<'a>(files: &MoveFiles<'_>, a: &'a MoveAnswers<'_>) -> BTreeMap<&'a str, BTreeSet<String>> {
    let first = usize::try_from(a.source.start_line).unwrap_or(usize::MAX);
    let last = usize::try_from(a.source.end_line).unwrap_or(usize::MAX);
    let moved = files.contents[&a.source.file].lines().take(last).skip(first.saturating_sub(1)).collect::<Vec<_>>().join("\n");
    let mut names = BTreeMap::<&str, BTreeSet<String>>::new();
    for item in a.symbols.values().flatten() {
        if item.id != a.source.id && refactor::has_swift_name_token(&moved, &item.name) {
            names.entry(&item.name).or_default().insert(item.id.clone());
        }
    }
    names
}

fn named_ids(files: &MoveFiles<'_>, ting: &dyn ting::Ting, name: &str) -> Result<Vec<String>, Box<Answer>> {
    let reply = ting.symbol(files.repo, name).map(Lookup::Answered);
    Ok(match lookup_refusal(Verb::Move, name, reply)? {
        SymbolAnswer::Found(found) => vec![found.place.id],
        SymbolAnswer::Ambiguous(places) => places.into_iter().map(|place| place.id).collect(),
        SymbolAnswer::Stale { .. } => return Err(stale(name)),
        SymbolAnswer::NotFound { .. } | SymbolAnswer::NotIndexed { .. } => Vec::new(),
    })
}

fn evidence(files: &MoveFiles<'_>, ting: &dyn ting::Ting, id: &str) -> Result<Option<ReferencesAnswer>, Box<Answer>> {
    let mut refs = match ting.references(files.repo, id) {
        Ok(Lookup::NotFound { .. } | Lookup::Ambiguous(_)) => return Ok(None),
        reply => lookup_refusal(Verb::Move, id, reply)?,
    };
    for file in &refs.files {
        let changed = files.contents.get(&file.file)
            .is_some_and(|text| file.hash.as_ref() != Some(&files::hash_bytes(text.as_bytes())));
        if file.stale || changed {
            return Err(stale(&file.file));
        }
    }
    if !refs.completeness.complete && !name_only_alone(&refs.completeness) {
        refs.places.iter_mut().for_each(|place| place.verified = false);
    }
    Ok((refs.id == id).then_some(refs))
}
