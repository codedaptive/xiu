// codechi:test zut
use super::import_line_number::import_line_number;
use ting::ImportLine;

#[test]
fn import_line_number_rows() {
    for (line, expected) in [(0, 0), (7, 7), (u32::MAX, 4_294_967_295usize)] {
        let import = ImportLine { line, text: String::new(), names: vec![], from: None };
        assert_eq!(import_line_number(&import), expected, "line {line}");
    }
}
