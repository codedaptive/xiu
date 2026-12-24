// codechi:test zit
use crate::{cut_symbol, CutSymbolRefusal, RemoveRefusal, RemovedSymbol, SymbolCut, SymbolLineRange, SymbolLinesRefusal};

type SuccessRow<'a> = (&'a str, &'a [u8], usize, usize, &'a str, &'a str, &'a str, &'a [u8], usize, usize, usize);

type RefusalRow<'a> = (&'a str, &'a [u8], usize, usize, &'a str, &'a str, CutSymbolRefusal);

#[test]
fn cut_symbol_success_rows() {
    let rows: [SuccessRow; 10] = [
        ("swift CRLF invalid bytes blank", b"func f() {}\r\n\r\n// \xff\r\n", 1, 1, "f", "swift", "func f() {}\r\n", b"\r\n// \xff\r\n", 1, 1, 0),
        ("typescript CRLF invalid bytes blank", b"function f() {}\r\n\r\n// \xff\r\n", 1, 1, "f", "typescript", "function f() {}\r\n", b"\r\n// \xff\r\n", 1, 1, 0),
        ("go CRLF invalid bytes blank", b"func f() {}\r\n\r\n// \xff\r\n", 1, 1, "f", "go", "func f() {}\r\n", b"\r\n// \xff\r\n", 1, 1, 0),
        ("typescript JSDoc kept", b"/** d */\nfunction f() {}\n", 2, 2, "f", "typescript", "function f() {}\n", b"/** d */\n", 2, 2, 9),
        ("python invalid bytes blank", b"def f(): pass\n\n# \xff\n", 1, 1, "f", "python", "def f(): pass\n", b"\n# \xff\n", 1, 1, 0),
        ("rust attributes", b"fn a() {}\n#[test]\n/// docs\nfn b() {\n}\nfn c() {}\n", 4, 5, "b", "rust", "#[test]\n/// docs\nfn b() {\n}\n", b"fn a() {}\nfn c() {}\n", 2, 5, 10),
        ("python decorator", b"x = 1\n@decorator\ndef f():\n    pass\ny = 2\n", 3, 4, "f", "python", "@decorator\ndef f():\n    pass\n", b"x = 1\ny = 2\n", 2, 4, 6),
        ("plain rust", b"fn a() {}\nfn b() {}\nfn c() {}\n", 2, 2, "b", "rust", "fn b() {}\n", b"fn a() {}\nfn c() {}\n", 2, 2, 10),
        ("invalid utf8", b"\xff\nfn b() { \xff }\n\xff\n", 2, 2, "b", "rust", "fn b() { \u{fffd} }\n", b"\xff\n\xff\n", 2, 2, 2),
        ("crlf", b"fn a() {}\r\n#[test]\r\nfn b() {\r\n}\r\nfn c() {}\r\n", 3, 4, "b", "rust", "#[test]\r\nfn b() {\r\n}\r\n", b"fn a() {}\r\nfn c() {}\r\n", 2, 4, 11),
    ];
    for (case, content, start, end, name, language, text, kept, first, last, offset) in rows {
        let want = SymbolCut {
            symbol: SymbolLineRange { start_line: first, end_line: last },
            text: text.to_string(),
            removed: RemovedSymbol { content: kept.to_vec(), start_line: first, end_line: last, offset },
        };
        assert_eq!(cut_symbol(content, start, end, name, language), Ok(want), "{case}");
    }
}

#[test]
fn cut_symbol_refusal_rows() {
    let rows: [RefusalRow; 5] = [
        ("swift annotation", b"@available(iOS 13, *)\nfunc f() {}", 2, 2, "f", "swift", CutSymbolRefusal::Lines(SymbolLinesRefusal::Annotation { line: 1 })),
        ("typescript decorator", b"@Component()\nclass F {}", 2, 2, "F", "typescript", CutSymbolRefusal::Lines(SymbolLinesRefusal::Annotation { line: 1 })),
        ("outside", b"fn f() {}\n", 1, 2, "f", "rust", CutSymbolRefusal::Lines(SymbolLinesRefusal::OutsideFile { start_line: 1, end_line: 2, line_count: 1 })),
        ("parted", b"#[test]\n\nfn f() {}\n", 3, 3, "f", "rust", CutSymbolRefusal::Lines(SymbolLinesRefusal::PartedRun { line: 1 })),
        ("name absent after widening", b"#[test]\nfn f() {}\n", 2, 2, "missing", "rust", CutSymbolRefusal::Remove(RemoveRefusal::NameNotInRange { name: "missing".to_string(), start_line: 1, end_line: 2 })),
    ];
    for (case, content, start, end, name, language, want) in rows {
        assert_eq!(cut_symbol(content, start, end, name, language), Err(want), "{case}");
    }
}
