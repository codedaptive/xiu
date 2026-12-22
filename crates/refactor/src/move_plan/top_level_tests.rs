// codechi:test zut
use super::top_level;
use ting::FileSymbol;

#[test]
fn only_file_level_names() {
    for (qualified, expected) in [("f", true), ("Class.f", false), ("m::f", false)] {
        let item = FileSymbol { id: format!("a.py::{qualified}"), name: "f".into(), kind: "function".into(),
            start_line: 1, end_line: 2, start_byte: 0, end_byte: 20 };
        assert_eq!(top_level("a.py", &item), expected, "{qualified}");
    }
}
