use crate::support::{ccxiu, Item, Scratch, TingIndex};

#[test]
#[ignore]
fn a14_rename_whole_word_refactor_b_python() {
    let item = Item::with_ting("A14", "rename changes Python references and whole words in test names");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("a14-python");
    s.write("sample.py", b"def Get():\n    return 1\n\ndef GetUser():\n    return Get()\n");
    s.write("test_sample.py", b"from sample import Get, GetUser\n\n\
        def test_Get_ok():\n    assert Get() == 1\n\n\
        def test_GetUser():\n    assert GetUser() == 1\n");
    let s = TingIndex::init(s);

    let rename = ccxiu(&s, "rename").positional("Get").positional("Fetch").run();
    assert_eq!(rename.code, 0, "{}", rename.describe());
    assert_eq!(s.read("sample.py"), b"def Fetch():\n    return 1\n\ndef GetUser():\n    return Fetch()\n");
    assert_eq!(s.read("test_sample.py"), b"from sample import Fetch, GetUser\n\n\
        def test_Fetch_ok():\n    assert Fetch() == 1\n\n\
        def test_GetUser():\n    assert GetUser() == 1\n");
}

#[test]
#[ignore]
fn a14_rename_whole_word_refactor_b_rust() {
    let item = Item::with_ting("A14", "rename changes Rust references and whole words in test names");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("a14-rust");
    s.write("Cargo.toml", b"[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    s.write("src/lib.rs", b"pub fn Get() -> u8 { 1 }\npub fn GetUser() -> u8 { Get() }\n\
        #[test]\nfn test_Get_ok() { assert_eq!(Get(), 1); }\n\
        #[test]\nfn test_GetUser() { assert_eq!(GetUser(), 1); }\n");
    let s = TingIndex::init(s);

    let rename = ccxiu(&s, "rename").positional("Get").positional("Fetch").run();
    assert_eq!(rename.code, 0, "{}", rename.describe());
    assert_eq!(s.read("src/lib.rs"), b"pub fn Fetch() -> u8 { 1 }\npub fn GetUser() -> u8 { Fetch() }\n\
        #[test]\nfn test_Fetch_ok() { assert_eq!(Fetch(), 1); }\n\
        #[test]\nfn test_GetUser() { assert_eq!(GetUser(), 1); }\n");
}
