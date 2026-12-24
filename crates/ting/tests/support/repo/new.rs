use super::Repo;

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
}
