// codechi:test zit
//! undo_steps: sides at their old hash dropped (an unchanged write too), at their new hash kept (writes back first),
//! otherwise Stale.

use super::{undo_steps, Side};
use crate::FilesError;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn side(path: &str, old_hash: Option<&str>, new_hash: Option<&str>, old_bytes: Option<&[u8]>) -> Side {
    Side {
        path: PathBuf::from(path),
        old_hash: old_hash.map(str::to_string),
        new_hash: new_hash.map(str::to_string),
        old_bytes: old_bytes.map(<[u8]>::to_vec),
        link: None,
        link_hashed: false,
    }
}

/// (name, each path's hash on disk, the step paths in order or "<stale path> <found hash>")
type Case = (&'static str, &'static [(&'static str, &'static str)], Result<&'static [&'static str], &'static str>, Option<Side>, &'static [&'static str]);

#[test]
fn undo_steps_cases() {
    // A move a -> b, a create c, a write u that left the file unchanged, then a write w.
    let sides = || {
        vec![
            side("a", Some("ha"), None, Some(b"A")),
            side("b", None, Some("ha"), None),
            side("c", None, Some("hc"), None),
            side("u", Some("u0"), Some("u0"), Some(b"U")),
            side("w", Some("w0"), Some("w1"), Some(b"W")),
        ]
    };
    let mut link = side("link", Some("hl"), None, None);
    link.link = Some("target".into());
    link.link_hashed = true;
    let cases: [Case; 5] = [
        ("link restored before delete", &[("b", "ha"), ("u", "u0"), ("w", "w0"), ("a", "ha")], Ok(&["link", "b"]), Some(link), &["a", "b", "c", "u", "w", "link"]),
        // u is at its new hash too, but that is also its old hash: dropped, not rewritten.
        ("all at new: writes back first, unchanged u dropped", &[("b", "ha"), ("c", "hc"), ("u", "u0"), ("w", "w1")], Ok(&["a", "w", "b", "c"]), None, &["a", "b", "c", "u", "w"]),
        ("all at old: nothing to do", &[("a", "ha"), ("u", "u0"), ("w", "w0")], Ok(&[]), None, &["a", "b", "c", "u", "w"]),
        ("half restored", &[("a", "ha"), ("b", "ha"), ("c", "hc"), ("u", "u0"), ("w", "w0")], Ok(&["b", "c"]), None, &["a", "b", "c", "u", "w"]),
        ("w changed since", &[("b", "ha"), ("c", "hc"), ("u", "u0"), ("w", "zz")], Err("w zz"), None, &["a", "b", "c", "u", "w"]),
    ];
    for (name, disk, expected, link, expected_observed) in cases {
        let disk: HashMap<&Path, String> =
            disk.iter().map(|(path, hash)| (Path::new(*path), hash.to_string())).collect();
        let mut observed = Vec::new();
        let mut input = sides();
        if let Some(link) = link { input.push(link); }
        let outcome = undo_steps(input, |side| {
            observed.push(side.path.clone());
            Ok(disk.get(side.path.as_path()).cloned())
        });
        let outcome = match outcome {
            Ok(steps) => Ok(steps.iter().map(|side| side.path.to_string_lossy().into_owned()).collect::<Vec<_>>()),
            Err(FilesError::Stale { path, expected: Some(want), found: Some(found) }) if want == "w1" => {
                Err(format!("{} {found}", path.display()))
            }
            Err(other) => panic!("{name}: {other:?}"),
        };
        let expected = expected.map(|paths| paths.iter().map(|path| path.to_string()).collect()).map_err(str::to_string);
        assert_eq!(outcome, expected, "{name}");
        assert_eq!(observed, expected_observed.iter().copied().map(PathBuf::from).collect::<Vec<_>>(), "{name}: every side observed");
    }
}
