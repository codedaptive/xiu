// codechi:test zit
use super::{delete_rust::delete, support::Scratch};
use std::fs;

#[test]
fn gap_rust_delete_run() {
    let s = Scratch::new();
    delete(&s, "mod mid;\n\n/// Root.\n#[inline]\n", false, false, 0);
    assert_eq!(fs::read(s.repo.join("lib.rs")).unwrap(), b"mod mid;\n\nfn keep() {}\n");
}

macro_rules! refusal {
    ($name:ident, $prefix:literal, $reason:literal) => {
        #[test]
        fn $name() {
            let s = Scratch::new();
            let answer = delete(&s, $prefix, false, false, 1);
            assert_eq!(answer["reason"], $reason, "{answer}");
            assert_eq!(fs::read_to_string(s.repo.join("lib.rs")).unwrap(),
                concat!($prefix, "fn root() { mid::middle(); }\nfn keep() {}\n"));
        }
    };
}

refusal!(gap_rust_delete_parted, "#[inline]\n\n",
    "lib.rs:1: an attribute, decorator or doc line parted from the symbol");
refusal!(gap_rust_delete_multiline_attribute, "#[allow(\n    dead_code\n)]\n",
    "lib.rs:3: the last line of an attribute or decorator over several lines");
refusal!(gap_rust_delete_doc_block, "/**\n * Root.\n */\n",
    "lib.rs:3: a block comment over several lines or a doc block, which may hide an attribute");
