use crate::support::{ccxiu, Item, Scratch, TingIndex};
use serde_json::json;

const LIB: &str = "src/lib.rs";

fn remove_target(id: &'static str, title: &'static str, original: &[u8]) {
    let item = Item::with_ting(id, title);
    if !item.runs() { return; }
    let s = Scratch::new("rust-target");
    s.write(LIB, original);
    let s = TingIndex::init(s);
    let delete = ccxiu(&s, "delete").positional("target").run();
    assert_eq!(delete.code, 0, "{}", delete.describe());
    assert_eq!(delete.outcome(), "written", "{}", delete.describe());
    assert_eq!(delete.answer()["removed"], json!(["src/lib.rs::target"]));
    assert_eq!(s.read(LIB), b"fn before() {}\n\nfn keep() {}\n");
}

#[test]
#[ignore]
fn gap_rust_delete_off() {
    remove_target("GAP-delete-rust-off", "delete removes only the unreached Rust function",
        b"fn before() {}\n\nfn target() {}\nfn keep() {}\n");
}

#[test]
#[ignore]
fn gap_rust_delete_run() {
    remove_target("GAP-delete-rust-run", "delete takes the Rust doc and attribute run",
        b"fn before() {}\n\n/// Target.\n#[inline]\nfn target() {}\nfn keep() {}\n");
}

#[test]
#[ignore]
fn gap_rust_delete_reached() {
    let item = Item::with_ting("A17", "delete refuses a reached Rust function and names its caller");
    if !item.runs() { return; }
    let s = Scratch::new("rust-reached");
    let original = b"fn target() {}\nfn caller() { target(); }\n";
    s.write(LIB, original);
    let s = TingIndex::init(s);
    let delete = ccxiu(&s, "delete").positional("target").run();
    assert_eq!(delete.code, 1, "{}", delete.describe());
    assert!(delete.answer()["reason"].as_str().unwrap().contains("src/lib.rs::caller"), "{}", delete.describe());
    assert_eq!(s.read(LIB), original);
}

#[test]
#[ignore]
fn gap_rust_delete_cascade() {
    let item = Item::with_ting("A18", "delete previews and applies a Rust chain up to a shared callee");
    if !item.runs() { return; }
    let s = Scratch::new("rust-chain");
    let original = b"fn root() { middle(); }\nfn middle() { leaf(); }\nfn leaf() { shared(); }\n\
        fn shared() {}\nfn keep() { shared(); }\n";
    s.write(LIB, original);
    let s = TingIndex::init(s);
    let chain = json!(["src/lib.rs::root", "src/lib.rs::middle", "src/lib.rs::leaf"]);
    let preview = ccxiu(&s, "delete").positional("root").arg("cascade", "preview").run();
    assert_eq!(preview.code, 0, "{}", preview.describe());
    assert_eq!(preview.answer()["chain"], chain, "{}", preview.describe());
    assert_eq!(s.read(LIB), original);
    let apply = ccxiu(&s, "delete").positional("root").arg("cascade", "apply").run();
    assert_eq!(apply.code, 0, "{}", apply.describe());
    assert_eq!(apply.outcome(), "written", "{}", apply.describe());
    assert_eq!(apply.answer()["removed"], chain, "{}", apply.describe());
    assert_eq!(s.read(LIB), b"fn shared() {}\nfn keep() { shared(); }\n");
}
