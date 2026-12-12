use super::{move_error, MoveAnswers, MoveFiles};
use crate::answer::{files_error_answer, Answer, Outcome};
use crate::args::Verb;
use crate::kept::check_path_target;
use files::TargetOp::{Create, Write};
use std::path::Path;
use ting::ReferencesAnswer;

pub(super) fn read_move_files(
    repo: &Path, walls: Option<&str>, kept: &[files::Kept], a: &MoveAnswers<'_>, refs: &ReferencesAnswer,
) -> Result<MoveFiles, Box<Answer>> {
    let check = |file: &str, op| check_path_target(Verb::Move, repo, walls, kept, file, op);
    let mut files = MoveFiles::default();
    let target = &a.modules[a.target];
    check(&a.source.file, Write)?;
    if target.hash.is_some() {
        check(a.target, Write)?;
    } else {
        check(a.target, Create).map_err(|error| {
            match files::check_target(repo, walls, Path::new(a.target), Create) {
                Err(files::FilesError::Exists { .. }) => stale(a.target),
                _ => error,
            }
        })?;
        if a.language == "rust" {
            if let Some(parent) = &target.parent { check(parent, Write)?; }
        } else {
            package_facts(repo, a.target, &mut files);
            if !files.folder_has_init && files.siblings_have_init { check(&files.init_path, Create)?; }
        }
    }
    for path in &a.importers { check(path, Write)?; }
    let parent = target.parent.iter().filter(|_| target.hash.is_none() && a.language == "rust");
    for path in a.imports.keys().chain(parent) {
        if files.contents.contains_key(path) { continue; }
        let content = read_file(repo, path, a, refs)?;
        files.contents.insert(path.clone(), content);
    }
    Ok(files)
}

fn read_file(repo: &Path, path: &str, a: &MoveAnswers<'_>, refs: &ReferencesAnswer) -> Result<String, Box<Answer>> {
    let bytes = files::read_current_at(repo, Path::new(path))
        .map_err(|e| Box::new(files_error_answer(Verb::Move, e)))?.ok_or_else(|| stale(path))?;
    let hash = files::hash_bytes(&bytes);
    let indexed = a.modules.values().flat_map(|m| m.files.iter().flatten()).chain(&refs.files);
    if (path == a.source.file && a.source.hash != hash)
        || a.modules.get(path).is_some_and(|m| m.hash.as_ref() != Some(&hash))
        || indexed.filter(|f| f.file == path).any(|f| f.hash.as_ref() != Some(&hash)) {
        return Err(stale(path));
    }
    String::from_utf8(bytes).map_err(|_| move_error(Outcome::Refused, format!("{path}: not UTF-8")))
}

fn stale(path: &str) -> Box<Answer> {
    move_error(Outcome::Stale, format!("{path}: stale hash"))
}

fn package_facts(repo: &Path, target: &str, files: &mut MoveFiles) {
    let init = Path::new(target).with_file_name("__init__.py");
    files.init_path = init.to_string_lossy().into_owned();
    files.folder_has_init = init == Path::new(target) || repo.join(&init).symlink_metadata().is_ok();
    if files.folder_has_init { return; }
    let Some(folder) = init.parent() else { return };
    let Some(parent) = folder.parent() else { return };
    let Ok(root) = repo.canonicalize() else { return };
    let Ok(parent) = repo.join(parent).canonicalize() else { return };
    if !parent.starts_with(root) { return; }
    let Ok(entries) = parent.read_dir() else { return };
    files.siblings_have_init = entries.flatten().any(|entry| {
        entry.file_type().is_ok_and(|t| t.is_dir()) && entry.path().join("__init__.py")
            .symlink_metadata().is_ok_and(|m| m.is_file())
    });
}
