//! The difference between two folder snapshots taken by `snapshot`.

use std::collections::BTreeMap;
use std::path::PathBuf;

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
