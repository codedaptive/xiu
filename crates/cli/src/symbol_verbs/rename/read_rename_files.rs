use crate::answer::{file_answer, files_error_answer, Answer, Outcome};
use crate::args::Verb;
use crate::kept::check_edit_target;
use crate::symbol_verbs::place_span;
use refactor::{FilePlaces, Place, PlaceKind};
use std::collections::HashMap;
use std::path::Path;
use ting::{ReferencePlace, ReferencesAnswer};

type Inputs = (Vec<FilePlaces>, Vec<(String, u64)>);

pub fn read_rename_files(
    disk: &dyn files::Disk,
    repo: &Path, walls: Option<&str>, kept: &[files::Kept], verb: Verb, answer: &ReferencesAnswer,
) -> Result<Inputs, Box<Answer>> {
    let mut targets: HashMap<&str, Vec<&ReferencePlace>> = HashMap::new();
    for place in &answer.places {
        if place.verified || place.kind == ting::PlaceKind::TestName {
            targets.entry(&place.file).or_default().push(place);
        }
    }
    let files: Vec<_> = answer.files.iter().filter(|f| targets.contains_key(f.file.as_str())).collect();
    for file in &files {
        check_edit_target(disk, verb, repo, walls, kept, &file.file)?;
    }
    let stale = |path: &str| Box::new(file_answer(verb, Outcome::Stale, vec![], Some(format!("{path}: stale hash"))));
    if let Some(place) = answer.places.iter().find(|p| {
        targets.contains_key(p.file.as_str()) && !files.iter().any(|f| f.file == p.file)
    }) {
        check_edit_target(disk, verb, repo, walls, kept, &place.file)?;
        return Err(stale(&place.file));
    }
    let mut inputs = Vec::new();
    let mut hashes = Vec::new();
    for file in files {
        let path = &file.file;
        let content = files::read_current_at_on(disk, repo, Path::new(path))
            .map_err(|e| Box::new(files_error_answer(verb, e)))?.ok_or_else(|| stale(path))?;
        let hash = files::hash_bytes(&content);
        if file.hash.as_ref() != Some(&hash) {
            return Err(stale(path));
        }
        hashes.push((hash, edits::char_count(Some(&content))));
        inputs.push(FilePlaces { path: path.clone(), content, places: vec![] });
    }
    for input in &mut inputs {
        for place in &targets[input.path.as_str()] {
            input.places.push(mapped(verb, &input.content, place)?);
        }
    }
    Ok((inputs, hashes))
}

fn mapped(verb: Verb, content: &[u8], place: &ReferencePlace) -> Result<Place, Box<Answer>> {
    let Some((start_byte, end_byte)) = place_span(content, place.line, place.col, place.end_col) else {
        let reason = format!("{}:{}: invalid reference span", place.file, place.line);
        return Err(Box::new(file_answer(verb, Outcome::Refused, vec![], Some(reason))));
    };
    let kind = match place.kind {
        ting::PlaceKind::Definition => PlaceKind::Definition,
        ting::PlaceKind::Use => PlaceKind::Use,
        ting::PlaceKind::Import => PlaceKind::Import,
        ting::PlaceKind::TestName => PlaceKind::TestName,
    };
    Ok(Place { start_byte, end_byte, kind, verified: place.verified })
}
