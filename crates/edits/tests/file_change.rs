// codechi:test rit
use edits::{apply_within_on, plan_write, Applied, BaseHash, WriteRequest};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use ting::FakeTing;

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "xiu-edits-file-change-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn apply_create() {
    let dir = ScratchDir::new();
    let target = dir.0.join("a.txt");
    let ting = FakeTing::default();
    let request = WriteRequest {
        path: "a.txt".into(),
        content: "new content\n".into(),
        base_hash: Some(BaseHash::Absent),
        dry_run: false,
    };
    let current = files::read_current_at(&dir.0, Path::new("a.txt")).unwrap();
    let plan = plan_write(&dir.0, "a.txt", &request, current.as_deref(), &ting).unwrap();
    assert!(plan.create);
    let result = apply_within_on(&files::RealDisk, &dir.0, None, &target, &plan, &ting).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"new content\n");
    assert_eq!(result, Applied { note: None, ting_told: true });
    assert_eq!(*ting.changed.borrow(), vec![vec!["a.txt".to_owned()]]);
}
