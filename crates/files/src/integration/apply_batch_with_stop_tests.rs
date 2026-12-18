// codechi:test zit
//! Batch stop hooks observe each completed item.

use super::scratch_dir_tests::ScratchDir;
use crate::{apply_batch_with_stop, BatchItem, StopHook};
use std::cell::RefCell;
use std::fs;
use std::path::Path;

struct Recorder<'a> {
    root: &'a Path,
    calls: RefCell<Vec<(usize, usize)>>,
}

impl StopHook for Recorder<'_> {
    fn after_item(&self, done: usize) {
        let written = ["a", "b", "c"].iter()
            .filter(|path| fs::read(self.root.join(path)).is_ok_and(|bytes| bytes == b"new\n"))
            .count();
        self.calls.borrow_mut().push((done, written));
    }
}

type Case = (&'static str, bool, bool, &'static [(usize, usize)]);

#[test]
fn apply_batch_with_stop_cases() {
    let cases: [Case; 3] = [
        ("hook", true, false, &[(1, 1), (2, 2), (3, 3)]),
        ("none", false, false, &[]),
        ("repeat", true, true, &[]),
    ];
    let mut failed = Vec::new();
    for (name, use_hook, repeat, expected) in cases {
        if std::panic::catch_unwind(|| {
            let dir = ScratchDir::new();
            let root = dir.path();
            let items: Vec<_> = ["a", "b", "c"].iter().map(|path| BatchItem::Write {
                path: (*path).into(), old_hash: None, bytes: b"new\n".to_vec(),
            }).collect();
            let hook = Recorder { root, calls: RefCell::new(Vec::new()) };
            if repeat {
                let first = apply_batch_with_stop(root, None, b"batch", &items, None).unwrap();
                assert!(!first.already_done, "{name}");
            }
            let stop = if use_hook { Some(&hook as &dyn StopHook) } else { None };
            let outcome = apply_batch_with_stop(root, None, b"batch", &items, stop).unwrap();
            assert_eq!(outcome.already_done, repeat, "{name}");
            assert_eq!(hook.calls.borrow().as_slice(), expected, "{name}");
            for path in ["a", "b", "c"] {
                assert_eq!(fs::read(root.join(path)).unwrap(), b"new\n", "{name}: {path}");
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
