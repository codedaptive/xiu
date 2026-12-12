//! Acceptance item A8: `undo <batch_id>` restores a finished batch (docs/spec/ACCEPT-xiu.md, Step 1).

use crate::support::{ccxiu, diff, sha256_hex, snapshot, Item, Scratch};

#[test]
#[ignore]
fn a8_undo() {
    let _item = Item::new("A8", "undo restores every file of a finished batch");
    let s = Scratch::new("a8");
    let files = [("u1.txt", "uniform one\n"), ("u2.txt", "uniform two\n"), ("u3.txt", "uniform three\n")];
    for (path, text) in files {
        s.write(path, text.as_bytes());
    }
    let before = snapshot(s.repo());
    let [h1, h2, h3] = files.map(|(_, text)| sha256_hex(text.as_bytes()));
    let items = format!(
        r#"[{{"op":"edit_file","path":"u1.txt","old_string":"uniform","new_string":"UNIFORM","base_hash":"{h1}"}},{{"op":"move_file","path":"u2.txt","destination":"moved/u2.txt","expected_hash":"{h2}"}},{{"op":"delete_file","path":"u3.txt","expected_hash":"{h3}"}}]"#
    );
    let batch = ccxiu(&s, "batch").arg("items", &items).run();
    assert_eq!(batch.code, 0, "batch exit\n{}", batch.describe());
    assert_eq!(batch.outcome(), "written", "batch outcome\n{}", batch.describe());
    let id = batch.batch_id();

    // Preconditions: the batch really changed all three files, so the undo check below is not vacuous.
    assert_ne!(s.read("u1.txt"), b"uniform one\n", "u1.txt not edited\n{}", batch.describe());
    assert!(!s.exists("u2.txt") && s.exists("moved/u2.txt"), "u2.txt not moved\n{}", batch.describe());
    assert!(!s.exists("u3.txt"), "u3.txt not deleted\n{}", batch.describe());

    let undo = ccxiu(&s, "undo").positional(&id).run();
    let mut wrong = Vec::new();
    if undo.code != 0 {
        wrong.push(format!("undo exit {} (want 0)", undo.code));
    }
    // `.xiu` may keep the batch record (it is the undo record), and the emptied `moved` folder may stay; any other
    // difference, moved/u2.txt included, is a file the undo did not restore.
    wrong.extend(diff(&before, &snapshot(s.repo())).into_iter().filter(|line| {
        let path = line.split_once(' ').map_or(line.as_str(), |(_, p)| p);
        !(path.starts_with(".xiu") || path == "moved")
    }));
    for (path, text) in files {
        if !s.exists(path) || s.read(path) != text.as_bytes() {
            wrong.push(format!("{path} not restored"));
        }
    }
    assert!(wrong.is_empty(), "{}\n{}", wrong.join("; "), undo.describe());
}
