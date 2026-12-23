// codechi:test zut
use super::{run_batch, BatchItemRequest, WriteScope};
use crate::answer::Outcome;
use crate::args::{Verb, VerbCall};
use edits::EditFileRequest;
use files::{Disk, MemoryDisk};
use std::path::Path;
use ting::{FakeTing, ParseCheckAnswer, TingError};

#[test]
fn run_batch_sibling_batch_rows() {
    let repo = Path::new("/repo");
    for (name, dry_run, repeat, note, notification_error, invalid) in [
        ("dry-run", true, false, false, false, false),
        ("write", false, false, false, false, false),
        ("repeat", false, true, false, false, false),
        ("parse-note", false, false, true, false, false),
        ("notification", false, false, false, true, false),
        ("path-refusal", false, false, false, false, true),
    ] {
        let disk = MemoryDisk::new();
        disk.create_dir(repo).unwrap();
        disk.write_new(&repo.join("a.txt"), b"old").unwrap();
        let mut ting = FakeTing::default();
        if note {
            ting.parse_checks.insert(b"new".to_vec(), Ok(ParseCheckAnswer::Unsupported { reason: "no parser".into() }));
        }
        if notification_error { ting.change = Some(Err(TingError::NotAvailable)); }
        let path = if invalid { "../outside" } else { "a.txt" };
        let request = BatchItemRequest::EditFile(EditFileRequest {
            path: path.into(), old_string: "old".into(), new_string: "new".into(),
            replace_all: false, base_hash: None, dry_run: false,
        });
        let mut args = serde_json::Map::new();
        args.insert("items".into(), serde_json::json!([{ "path": path, "old_string": "old", "new_string": "new" }]));
        let call = VerbCall { verb: Verb::Batch, dry_run, args };
        let scope = WriteScope { disk: &disk, repo, walls: None, stop: None };
        let first = run_batch(&call, &[request.clone()], scope, &[], &ting);
        if invalid {
            assert_eq!(first.outcome, Outcome::Refused, "{name}");
            assert_eq!(first.reason.as_deref(), Some("item 0: `../outside` leads out of the repository."), "{name}");
            assert_eq!(disk.read(&repo.join("a.txt")).unwrap(), b"old", "{name}");
            continue;
        }
        assert_eq!(first.outcome, if dry_run { Outcome::Planned } else { Outcome::Written }, "{name}");
        assert_eq!(disk.read(&repo.join("a.txt")).unwrap(), if dry_run { b"old" } else { b"new" }, "{name}");
        assert_eq!(first.files.len(), 1, "{name}");
        assert_eq!(first.files[0].path, "a.txt", "{name}");
        assert!(first.batch_id.is_some(), "{name}");
        assert_eq!(first.parse_checked, !note, "{name}");
        assert_eq!(first.ting_told, !notification_error, "{name}");
        if note { assert_eq!(first.reason.as_deref(), Some("the parse check was not run: no parser"), "{name}"); }
        if notification_error {
            assert!(first.reason.as_deref().unwrap().contains("Code Chi Ting was not told of the change"), "{name}");
            assert_eq!(first.next, "run ccting changed a.txt once Code Chi Ting answers, or let its watcher catch up", "{name}");
        }
        if repeat {
            let again = run_batch(&call, &[request], scope, &[], &ting);
            assert_eq!(again.outcome, Outcome::Written, "{name}");
            assert!(again.repeated, "{name}");
            assert_eq!(again.reason.as_deref(), Some("already written; nothing changed"), "{name}");
            assert_eq!(again.batch_id, first.batch_id, "{name}");
            assert_eq!(disk.read(&repo.join("a.txt")).unwrap(), b"new", "{name}");
            assert_eq!(ting.changed.borrow().len(), 1, "{name}");
        }
    }
}
