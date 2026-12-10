//! Acceptance item A2: a wrong `base_hash` is stale and changes nothing (docs/spec/ACCEPT-xiu.md, Step 1).

use crate::support::{ccxiu, sha256_hex, Item, Scratch};

#[test]
#[ignore]
fn a2_stale_hash() {
    let _item = Item::new("A2", "edit-file with a wrong base_hash exits 4");
    let s = Scratch::new("a2");
    s.write("a.txt", b"one\ntwo\n");

    let run = ccxiu(&s, "edit-file")
        .positional("a.txt")
        .arg("old_string", "one")
        .arg("new_string", "uno")
        .arg("base_hash", &sha256_hex(b"something else"))
        .run();
    assert_eq!(run.code, 4, "exit code\n{}", run.describe());
    assert_eq!(run.outcome(), "stale", "outcome\n{}", run.describe());
    assert_eq!(s.read("a.txt"), b"one\ntwo\n", "file bytes must be unchanged\n{}", run.describe());
}
