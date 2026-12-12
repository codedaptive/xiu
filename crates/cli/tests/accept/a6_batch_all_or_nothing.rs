//! Acceptance item A6: a `batch` is all or nothing (docs/spec/ACCEPT-xiu.md, Step 1).

use crate::support::{ccxiu, sha256_hex, Item, Scratch};

#[test]
#[ignore]
fn a6_batch_all_or_nothing() {
    let _item = Item::new("A6", "batch with a stale last item changes nothing");
    let s = Scratch::new("a6");
    // (path, content, a word in it that each item replaces)
    let files = [
        ("f1.txt", "one apple\n", "apple"),
        ("f2.txt", "two pears\n", "pears"),
        ("f3.txt", "three plums\n", "plums"),
        ("f4.txt", "four figs\n", "figs"),
    ];
    for (path, text, _) in files {
        s.write(path, text.as_bytes());
    }
    // Items 1-3 carry each file's true hash; item 4 the hash of other bytes, so only the last item is stale.
    let items: Vec<String> = files
        .iter()
        .enumerate()
        .map(|(i, (path, text, word))| {
            let hash = if i == 3 { sha256_hex(b"not the content") } else { sha256_hex(text.as_bytes()) };
            format!(r#"{{"op":"edit_file","path":"{path}","old_string":"{word}","new_string":"x","base_hash":"{hash}"}}"#)
        })
        .collect();
    let run = ccxiu(&s, "batch").arg("items", &format!("[{}]", items.join(","))).run();

    let mut wrong = Vec::new();
    if run.code != 4 {
        wrong.push(format!("exit {} (want 4, stale)", run.code));
    }
    let outcome = run.outcome();
    if outcome != "stale" {
        wrong.push(format!("outcome {outcome} (want stale)"));
    }
    for (path, text, _) in files {
        if s.read(path) != text.as_bytes() {
            wrong.push(format!("{path} changed"));
        }
    }
    assert!(wrong.is_empty(), "{}\n{}", wrong.join("; "), run.describe());
}
