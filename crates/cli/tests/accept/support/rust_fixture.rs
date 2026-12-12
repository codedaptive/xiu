use super::lockfile::lockfile;
use super::scratch::Scratch;

pub fn rust_fixture(s: &Scratch, existing: bool) {
    s.write("Cargo.toml", b"[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    s.write("src/lib.rs", if existing { b"pub mod source;\npub mod target;\npub mod consumer;\npub mod consumer2;\n" } else { b"pub mod source;\npub mod consumer;\npub mod consumer2;\n" });
    s.write("src/source.rs", b"use std::cmp::max;\n\npub fn get() -> i32 { max(1, 2) }\n");
    s.write("src/consumer.rs", b"use crate::source::get;\n\n#[test]\nfn works() { assert_eq!(get(), 2); }\n");
    s.write("src/consumer2.rs", b"use crate::source::get;\n\npub fn result() -> i32 { get() }\n");
    if existing { s.write("src/target.rs", b"pub fn other() {}\n"); }
    lockfile(s);
}
