// codechi:test zit
use super::move_ting_answers;
use super::move_ting_answers_tests::refs;
use crate::answer::Outcome;
use crate::exit::exit_code_for;
use ting::{FakeTing, ModulePathAnswer, SymbolPlace};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "ccxiu-move-c1-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    fn visit(root: &Path, dir: &Path, entries: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let relative = path.strip_prefix(root).unwrap().to_path_buf();
            if entry.file_type().unwrap().is_dir() {
                entries.insert(relative, None);
                visit(root, &path, entries);
            } else {
                entries.insert(relative, Some(fs::read(path).unwrap()));
            }
        }
    }
    let mut entries = BTreeMap::new();
    visit(root, root, &mut entries);
    entries
}

fn check(language: &'static str, source_path: &str, target: &str, symbol: &str,
    text: &str, extra: &[(&str, &str)], reason: &str) {
    let scratch = Scratch::new();
    for (path, content) in extra.iter().copied().chain([(source_path, text)]) {
        let path = scratch.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    let before = snapshot(&scratch.0);
    assert!(!scratch.0.join(target).exists());
    let start = text[..text.find(symbol).unwrap()].rfind("func ").unwrap();
    let end = start + text[start..].find('}').unwrap() + 1;
    let source = SymbolPlace {
        id: format!("{source_path}::{symbol}"), name: symbol.into(), kind: "function".into(),
        file: source_path.into(), start_line: u32::try_from(text[..start].lines().count() + 1).unwrap(),
        end_line: u32::try_from(text[..end].lines().count()).unwrap(),
        start_byte: u64::try_from(start).unwrap(), end_byte: u64::try_from(end).unwrap(),
        hash: files::hash_bytes(text.as_bytes()),
    };
    let mut fake = FakeTing::default();
    fake.module_paths.insert((source_path.into(), language.into()), Ok(ModulePathAnswer::NotFound {
        file: source_path.into(), hash: Some(source.hash.clone()), language: language.into(), message: reason.into(),
    }));
    let answer = move_ting_answers(&scratch.0, &fake, &source, target, language, &refs()).unwrap_err();
    assert_eq!(answer.outcome, Outcome::Refused);
    assert_eq!(exit_code_for(answer.outcome).number(), 1);
    assert_eq!(answer.reason.as_deref(), Some(reason));
    assert_eq!(snapshot(&scratch.0), before);
    assert!(!scratch.0.join(target).exists());
}

macro_rules! row {
    ($name:ident, $language:expr, $source:expr, $target:expr, $symbol:expr, $text:expr, $extra:expr, $reason:expr) => {
        #[test]
        fn $name() {
            check($language, $source, $target, $symbol, $text, $extra, $reason);
        }
    };
}

row!(go_package_main, "go", "cmd/main.go", "cmd/moved.go", "greet",
    "package main\n\nfunc greet() string { return \"hello\" }\n\nfunc main() { println(greet()) }\n",
    &[("go.mod", "module example.com/app\n\ngo 1.22\n")], "C1: package main has no module path");
row!(go_external_test_package, "go", "widget/widget_test.go", "widget/moved_test.go", "TestWidget",
    "package widget_test\n\nimport \"testing\"\n\nfunc TestWidget(t *testing.T) { t.Log(\"widget\") }\n",
    &[("go.mod", "module example.com/app\n\ngo 1.22\n"),
      ("widget/widget.go", "package widget\n\nfunc Value() int { return 1 }\n")],
    "C1: external test package has no module path");
row!(go_outside_module, "go", "loose/value.go", "loose/moved.go", "Value",
    "package loose\n\nfunc Value() int { return 42 }\n", &[], "C1: Go file is outside a module");
row!(swift_outside_target, "swift", "Loose/Value.swift", "Loose/Moved.swift", "value",
    "func value() -> Int {\n    return 42\n}\n", &[], "C1: Swift file is outside a SwiftPM target");
