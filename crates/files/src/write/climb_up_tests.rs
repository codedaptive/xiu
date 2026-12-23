// codechi:test zut
use super::climb_up::climb_up;
use crate::FilesError;
use std::path::{Path, PathBuf};

#[test]
fn climb_up_steps_to_parent_or_refuses_at_root() {
    let root = if cfg!(windows) { "C:\\r" } else { "/r" };
    let canonical = if cfg!(windows) { "C:\\c" } else { "/c" };
    let below = if cfg!(windows) { "C:\\c\\a" } else { "/c/a" };
    let outside = if cfg!(windows) { "C:\\elsewhere\\a" } else { "/elsewhere/a" };
    let outside_parent = if cfg!(windows) { "C:\\elsewhere" } else { "/elsewhere" };
    let cases = [
        ("below the canonical root", below, Some(canonical)),
        ("outside the canonical root", outside, Some(outside_parent)),
        ("at the canonical root", canonical, None),
    ];
    for (name, start, expected) in cases {
        let mut location = PathBuf::from(start);
        let result = climb_up(Path::new(root), Path::new(canonical), Path::new("../x"), &mut location);
        match expected {
            Some(parent) => {
                assert!(result.is_ok(), "{name}: {result:?}");
                assert_eq!(location, Path::new(parent), "{name}");
            }
            None => {
                assert!(
                    matches!(&result, Err(FilesError::Refused { path, reason, why: crate::RefusedWhy::OutsideRoot })
                        if path == Path::new("../x") && reason == "outside the repository root: ../x"),
                    "{name}: {result:?}"
                );
                assert_eq!(location, Path::new(canonical), "{name}");
            }
        }
    }
}
