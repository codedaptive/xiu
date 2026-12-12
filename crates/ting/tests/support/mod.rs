use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

mod remove_repo;
mod scratch_state;
use scratch_state::ScratchState;

pub struct Repo(
    pub PathBuf,
    #[expect(dead_code, reason = "holds the private server through repository cleanup")] ScratchState,
);

impl Repo {
    pub fn new() -> Self {
        let state = ScratchState::new();
        #[cfg(unix)]
        let base = PathBuf::from("/tmp");
        #[cfg(not(unix))]
        let base = std::env::temp_dir();
        let path = base.join(format!(
            "ting-part-c-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        let repo = Self(path, state);
        std::fs::create_dir_all(repo.0.join("src/deep")).unwrap();
        std::fs::create_dir(repo.0.join("pkg")).unwrap();
        for (file, contents) in [
            ("Cargo.toml", "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
            ("main.go", "package main\n\nimport \"fmt\"\n\nfunc Hello() { fmt.Println(\"hi\") }\n"),
            ("src/lib.rs", concat!(
                "use std::collections::{HashMap, hash_map::Entry as E};\n",
                "use regex;\n",
                "pub mod deep;\n",
                "pub struct Thing;\n",
                "pub fn plus_one(x: i32) -> i32 { x + 1 }\n",
                "fn two(a: i32, b: i32) -> i32 { let c = a + b; c * 2 }\n",
                "fn early(x: i32) -> i32 { if x > 0 { return 1; } 2 }\n",
                "fn spawner() { std::thread::spawn(|| {}); }\n",
                "fn effect_target(x: i32) -> i32 { x * 2 }\n",
                "fn sequence() { println!(\"a\"); println!(\"b\"); }\n",
                "pub fn user() -> i32 { let mut v = vec![1]; plus_one(4) + effect_target(v.pop().unwrap()) + two(1, 2) + early(3) }\n",
            )),
            ("src/deep.rs", "pub mod leaf;\n"),
            ("src/deep/leaf.rs", "pub fn leafy() {}\n"),
            ("pkg/__init__.py", ""),
            ("pkg/mod.py", concat!(
                "import os.path, sys as system\n",
                "from . import x\n",
                "from os import (\n    path,\n    sep,\n)\n",
                "\ndef gen():\n    yield 1\n",
                "\nvalue = 0\n\ndef global_use():\n    global value\n    value = 1\n",
                "\nclass Box:\n    def method(self):\n        return 1\n",
            )),
        ] {
            std::fs::write(repo.0.join(file), contents).unwrap();
        }
        for (program, args) in [("git", vec!["init", "-q"]), ("ccting", vec!["init", "-y"])] {
            let output = Command::new(program).args(args).arg(&repo.0).output()
                .unwrap_or_else(|e| panic!("could not run {program}: {e}"));
            assert!(output.status.success(), "{program} init failed: {}", String::from_utf8_lossy(&output.stderr));
        }
        repo
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        remove_repo::remove_repo(&self.0);
    }
}

pub fn assert_hash(hash: Option<&str>) {
    let hash = hash.expect("missing disk hash");
    assert!(hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "invalid hash: {hash}");
}
