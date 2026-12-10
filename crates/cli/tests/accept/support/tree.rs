//! Folder snapshots. A5's "tree hash" of the folder is taken as this snapshot, compared whole: every folder and
//! every file's bytes, so any write, creation or removal shows in `diff`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Every folder (None) and file (Some(bytes)) under `root`, keyed by its path relative to `root`. Only the
/// top-level `.git` folder is skipped.
pub fn snapshot(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.unwrap_or_else(|e| panic!("read {}: {e}", dir.display())).path();
        let rel = path.strip_prefix(root).expect("path under root").to_path_buf();
        if rel == Path::new(".git") {
            continue;
        }
        if path.is_dir() {
            out.insert(rel, None);
            walk(root, &path, out);
        } else {
            let bytes = fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
            out.insert(rel, Some(bytes));
        }
    }
}

/// One line per path added, removed or changed between two snapshots, sorted.
pub fn diff(
    before: &BTreeMap<PathBuf, Option<Vec<u8>>>,
    after: &BTreeMap<PathBuf, Option<Vec<u8>>>,
) -> Vec<String> {
    let mut lines = Vec::new();
    for (path, old) in before {
        match after.get(path) {
            None => lines.push(format!("removed {}", path.display())),
            Some(new) if new != old => lines.push(format!("changed {}", path.display())),
            Some(_) => {}
        }
    }
    for path in after.keys().filter(|p| !before.contains_key(*p)) {
        lines.push(format!("added {}", path.display()));
    }
    lines.sort();
    lines
}
