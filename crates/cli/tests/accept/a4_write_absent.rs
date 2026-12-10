//! Acceptance item A4: `write` with `base_hash: absent` (docs/spec/ACCEPT-xiu.md, Step 1).

use crate::support::{ccxiu, sha256_hex, Item, Scratch};

#[test]
#[ignore]
fn a4_write_absent() {
    let _item = Item::new("A4", "write with base_hash absent");
    let s = Scratch::new("a4");
    s.write("a.txt", b"keep\n");

    let existing = ccxiu(&s, "write").positional("a.txt").arg("content", "new\n").arg("base_hash", "absent").run();
    assert_eq!(existing.code, 1, "existing file: exit code\n{}", existing.describe());
    assert_eq!(existing.outcome(), "refused", "existing file: outcome\n{}", existing.describe());
    assert_eq!(s.read("a.txt"), b"keep\n", "existing file must be unchanged\n{}", existing.describe());

    let fresh = ccxiu(&s, "write").positional("b.txt").arg("content", "fresh\n").arg("base_hash", "absent").run();
    assert_eq!(fresh.code, 0, "new file: exit code\n{}", fresh.describe());
    assert_eq!(s.read("b.txt"), b"fresh\n", "new file bytes\n{}", fresh.describe());
    assert_eq!(fresh.new_hash(0), sha256_hex(b"fresh\n"), "new file: new_hash\n{}", fresh.describe());
}
