use super::{call_place, inline_error};
use crate::answer::{files_error_answer, Answer, Outcome};
use crate::args::Verb;
use crate::kept::check_edit_target;
use refactor::InlineFile;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use ting::{CallSite, InlineCheckAnswer, SymbolPlace};

type InlineInputs = (Vec<InlineFile>, Vec<String>, Vec<u8>);

pub(super) fn read_inline_files(
    disk: &dyn files::Disk,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    place: &SymbolPlace,
    answer: &InlineCheckAnswer,
    delete: bool,
) -> Result<InlineInputs, Box<Answer>> {
    let mut targets: BTreeMap<&str, Vec<&CallSite>> = BTreeMap::new();
    for site in &answer.call_sites {
        targets.entry(&site.file).or_default().push(site);
    }
    targets.retain(|_, sites| sites.iter().any(|site| site.verified));
    if delete {
        targets.entry(&place.file).or_default();
    }
    for path in targets.keys() {
        check_edit_target(disk, Verb::Inline, repo, walls, kept, path)?;
    }
    let mut expected: HashMap<_, _> = answer.files.iter().map(|f| (f.file.as_str(), f.hash.as_ref())).collect();
    expected.entry(&place.file).or_insert(Some(&place.hash));
    let read_checked = |path: &str| {
        let stale = || inline_error(Outcome::Stale, format!("{path}: stale hash"));
        let hash = expected.get(path).copied().flatten().ok_or_else(stale)?;
        files::normalise_repo_path(path).map_err(|reason| {
            Box::new(files_error_answer(Verb::Inline, files::FilesError::Refused { path: path.into(), reason }))
        })?;
        let current = files::read_within(disk, repo, walls, Path::new(path))
            .map_err(|e| Box::new(files_error_answer(Verb::Inline, e)))?.ok_or_else(stale)?;
        if current.hash != *hash {
            return Err(stale());
        }
        Ok(current)
    };
    let mut inputs = Vec::new();
    let mut hashes = Vec::new();
    for path in targets.keys().copied() {
        let files::CurrentFile { bytes: content, hash } = read_checked(path)?;
        hashes.push(hash);
        inputs.push(InlineFile { path: path.into(), content, calls: vec![] });
    }
    let definition = match inputs.iter().find(|file| file.path == place.file) {
        Some(file) => file.content.clone(),
        None => read_checked(&place.file)?.bytes,
    };
    for file in &mut inputs {
        for site in &targets[file.path.as_str()] {
            file.calls.push(call_place(&file.content, site)?);
        }
    }
    Ok((inputs, hashes, definition))
}
