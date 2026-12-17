// codechi:test zit
//! ACCEPT A6: a stale fourth item leaves the entire batch untouched.

mod support;

mod integration {
    use super::support::{read, write, ScratchDir};
    use files::{apply_batch_within, hash_bytes, plan_batch_within, BatchItem, BatchOutcome, FilesError};
    use std::path::Path;

    /// plan_batch_within and apply_batch_within share this shape.
    type BatchCall = fn(&Path, Option<&str>, &[u8], &[BatchItem]) -> Result<BatchOutcome, FilesError>;

    #[test]
    fn stale_fourth_item_rejects_the_whole_batch() {
        let dir = ScratchDir::new();
        let root = dir.path();
        let originals: [(&str, &[u8]); 4] = [
            ("one.txt", b"old one\n"), ("two.txt", b"old two\n"),
            ("three.txt", b"old three\n"), ("four.txt", b"old four\n"),
        ];
        for (path, bytes) in originals {
            write(root, path, bytes);
        }
        let wrong = hash_bytes(b"not old four\n");
        let items: Vec<_> = originals.iter().enumerate().map(|(index, (path, bytes))| {
            BatchItem::Write {
                path: (*path).into(),
                old_hash: Some(if index == 3 { wrong.clone() } else { hash_bytes(bytes) }),
                bytes: b"replacement\n".to_vec(),
            }
        }).collect();
        let calls: [(&str, BatchCall); 2] = [("plan", plan_batch_within), ("apply", apply_batch_within)];
        for (name, call) in calls {
            match call(root, None, b"A6 four writes", &items) {
                Err(FilesError::Stale { path, expected, found }) => {
                    assert_eq!(path, Path::new("four.txt"), "{name}");
                    assert_eq!(expected, Some(wrong.clone()), "{name}");
                    assert_eq!(found, Some(hash_bytes(b"old four\n")), "{name}");
                }
                other => panic!("{name}: expected stale, got {other:?}"),
            }
            for (path, bytes) in originals {
                assert_eq!(read(root, path).as_deref(), Some(bytes), "{name}: {path}");
            }
            assert!(!root.join(".xiu").exists(), "{name}");
        }
    }
}
