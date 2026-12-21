use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

mod bounded;
mod bounded_within;
mod call_bound;
mod in_worker;
mod init_repo;
mod remove_repo;
mod run_held;
mod run_worker;
mod scratch_state;

pub use bounded::bounded;
use bounded_within::bounded_within;
use call_bound::CALL_BOUND;
pub use in_worker::in_worker;
use run_held::run_held;
use run_worker::run_worker;
use scratch_state::ScratchState;

pub struct Repo(
    pub PathBuf,
    #[expect(dead_code, reason = "holds the private server through repository cleanup")] ScratchState,
);

impl Repo {
    #[allow(dead_code, reason = "only part_c uses the default fixture")]
    pub fn new() -> Self {
        Self::with("ting-part-c", &[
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
        ])
    }

    pub fn with(prefix: &str, files: &[(&str, &str)]) -> Self {
        let state = ScratchState::new();
        #[cfg(unix)]
        let base = PathBuf::from("/tmp");
        #[cfg(not(unix))]
        let base = std::env::temp_dir();
        let path = base.join(format!(
            "{prefix}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        std::env::set_var("TING_TEST_REPO", &path);
        let repo = Self(path, state);
        for (file, contents) in files {
            let path = repo.0.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, contents).unwrap();
        }
        init_repo::init_repo(&repo.0).unwrap_or_else(|message| panic!("{message}"));
        repo
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        remove_repo::remove_repo(&self.0);
        std::env::remove_var("TING_TEST_REPO");
    }
}

#[allow(dead_code, reason = "the shared contract does not check disk hashes")]
pub fn assert_hash(hash: Option<&str>) {
    let hash = hash.expect("missing disk hash");
    assert!(hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "invalid hash: {hash}");
}
