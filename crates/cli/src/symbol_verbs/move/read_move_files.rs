use super::{move_error, stale, MoveAnswers, MoveFiles};
use crate::answer::{files_error_answer, Answer, Outcome};
use crate::args::Verb;
use crate::kept::check_path_target;
use files::TargetOp::{Create, Write};
use std::path::Path;
use ting::ReferencesAnswer;

pub(super) fn read_move_files<'a>(
    disk: &'a dyn files::Disk,
    repo: &'a Path,
    walls: Option<&'a str>,
    kept: &[files::Kept],
    a: &MoveAnswers<'_>,
    refs: &ReferencesAnswer,
) -> Result<MoveFiles<'a>, Box<Answer>> {
    let check = |file: &str, op| check_path_target(disk, Verb::Move, repo, walls, kept, file, op);
    let mut files = MoveFiles {
        disk,
        repo,
        walls,
        contents: Default::default(),
        folder_has_init: false,
        siblings_have_init: false,
        init_path: String::new(),
    };
    let target = &a.modules[a.target];
    check(&a.source.file, Write)?;
    if target.hash.is_some() {
        check(a.target, Write)?;
    } else {
        check(a.target, Create).map_err(|error| {
            match files::check_target_on(disk, repo, walls, Path::new(a.target), Create) {
                Err(files::FilesError::Exists { .. }) => stale(a.target),
                _ => error,
            }
        })?;
        if a.language == "rust" {
            if let Some(parent) = &target.parent { check(parent, Write)?; }
        } else {
            package_facts(disk, repo, a.target, &mut files);
            if !files.folder_has_init && files.siblings_have_init { check(&files.init_path, Create)?; }
        }
    }
    for path in &a.importers { check(path, Write)?; }
    let parent = target.parent.iter().filter(|_| target.hash.is_none() && a.language == "rust");
    for path in a.imports.keys().chain(parent) {
        if files.contents.contains_key(path) { continue; }
        let content = read_file(disk, repo, walls, path, a, refs)?;
        files.contents.insert(path.clone(), content);
    }
    Ok(files)
}

fn read_file(
    disk: &dyn files::Disk,
    repo: &Path, walls: Option<&str>, path: &str, a: &MoveAnswers<'_>, refs: &ReferencesAnswer,
) -> Result<String, Box<Answer>> {
    let files::CurrentFile { bytes, hash } = files::read_within(disk, repo, walls, Path::new(path))
        .map_err(|e| Box::new(files_error_answer(Verb::Move, e)))?.ok_or_else(|| stale(path))?;
    let indexed = a.modules.values().flat_map(|m| m.files.iter().flatten()).chain(&refs.files);
    if (path == a.source.file && a.source.hash != hash)
        || a.modules.get(path).is_some_and(|m| m.hash.as_ref() != Some(&hash))
        || indexed.filter(|f| f.file == path).any(|f| f.hash.as_ref() != Some(&hash)) {
        return Err(stale(path));
    }
    String::from_utf8(bytes).map_err(|_| move_error(Outcome::Refused, format!("{path}: not UTF-8")))
}


fn package_facts(disk: &dyn files::Disk, repo: &Path, target: &str, files: &mut MoveFiles<'_>) {
    let init = Path::new(target).with_file_name("__init__.py");
    files.init_path = init.to_string_lossy().into_owned();
    files.folder_has_init = init == Path::new(target) || disk.symlink_metadata(&repo.join(&init)).is_ok();
    if files.folder_has_init { return; }
    let Some(folder) = init.parent() else { return };
    let Some(parent) = folder.parent() else { return };
    let Ok(root) = disk.canonicalize(repo) else { return };
    let Ok(parent) = disk.canonicalize(&repo.join(parent)) else { return };
    if !parent.starts_with(root) { return; }
    let Ok(entries) = disk.read_dir(&parent) else { return };
    files.siblings_have_init = entries.into_iter().any(|name| {
        let child = parent.join(name);
        disk.symlink_metadata(&child).is_ok_and(|entry| entry.kind == files::EntryKind::Dir)
            && disk.symlink_metadata(&child.join("__init__.py"))
                .is_ok_and(|entry| entry.kind == files::EntryKind::File)
    });
}
