// codechi:test rit
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use edits::{apply_within_on, plan_resolved_edit_symbol_on, resolve_edit_symbol, Applied, EditSymbolRequest};
use ting::{FakeTing, FoundSymbol, ParseCheckAnswer, SymbolAnswer, SymbolPlace};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);
const DISK: &[u8] = b"fn a() {\r\n    1\r\n}\r\n";

struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "xiu-edits-edit-symbol-{}-{}",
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
fn edit_symbol_crlf_round_trip() {
    let dir = ScratchDir::new();
    fs::create_dir(dir.0.join("src")).unwrap();
    let target = dir.0.join("src/a.rs");
    fs::write(&target, DISK).unwrap();
    let found = FoundSymbol {
        place: SymbolPlace {
            id: "src/a.rs::a".into(), name: "a".into(), kind: "function".into(),
            file: "src/a.rs".into(), start_line: 1, end_line: 3,
            start_byte: 0, end_byte: 18, hash: files::hash_bytes(DISK),
        },
        source: "fn a() {\r\n    1\r\n}".into(),
    };
    let ting = FakeTing {
        symbols: [("src/a.rs::a".into(), Ok(SymbolAnswer::Found(found)))].into(),
        parse: Some(Ok(ParseCheckAnswer::Parses)),
        ..Default::default()
    };
    let request = EditSymbolRequest {
        symbol: "src/a.rs::a".into(), old_source: "fn a() {\n    1\n}".into(),
        new_source: "fn a() {\n    2\n}".into(), base_hash: None, dry_run: false,
    };
    let resolved = resolve_edit_symbol(&dir.0, &request, &ting).unwrap();
    let plan = plan_resolved_edit_symbol_on(&files::RealDisk, &dir.0, None, &request, &resolved, &ting).unwrap();
    assert_eq!(plan.entry.path, "src/a.rs");
    assert_eq!(apply_within_on(&files::RealDisk, &dir.0, None, &target, &plan, &ting).unwrap(), Applied { note: None, ting_told: true });
    assert_eq!(fs::read(&target).unwrap(), b"fn a() {\r\n    2\r\n}\r\n");
    assert_eq!(*ting.changed.borrow(), vec![vec!["src/a.rs".to_owned()]]);
}
