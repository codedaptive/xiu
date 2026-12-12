//! Acceptance item A1: an `edit-file` chain on the returned hash (docs/spec/ACCEPT-xiu.md, Step 1).

use crate::support::{ccxiu, sha256_hex, Item, Scratch};

#[test]
#[ignore]
fn a1_edit_file_chain() {
    let _item = Item::new("A1", "edit-file chain on the returned hash");
    let s = Scratch::new("a1");
    s.write("a.txt", b"hello world\n");

    let first = ccxiu(&s, "edit-file")
        .positional("a.txt")
        .arg("old_string", "hello")
        .arg("new_string", "howdy")
        .run();
    assert_eq!(first.code, 0, "first edit exit code\n{}", first.describe());
    assert_eq!(first.outcome(), "written", "first edit outcome\n{}", first.describe());
    let hash = first.new_hash(0);
    assert_eq!(hash, sha256_hex(b"howdy world\n"), "first edit new_hash\n{}", first.describe());

    // No read between the two edits: the second one's base_hash is the first one's answer.
    let second = ccxiu(&s, "edit-file")
        .positional("a.txt")
        .arg("old_string", "world")
        .arg("new_string", "there")
        .arg("base_hash", &hash)
        .run();
    assert_eq!(second.code, 0, "second edit exit code\n{}", second.describe());
    assert_eq!(second.outcome(), "written", "second edit outcome\n{}", second.describe());
    assert_eq!(second.new_hash(0), sha256_hex(b"howdy there\n"), "second edit new_hash\n{}", second.describe());
    assert_eq!(s.read("a.txt"), b"howdy there\n", "file bytes after the chain\n{}", second.describe());
}
