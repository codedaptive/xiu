// codechi:test zut
use crate::{cut_symbol, CutSymbolRefusal, RemoveRefusal, RemovedSymbol, SymbolCut, SymbolLineRange, SymbolLinesRefusal};

type SuccessRow<'a> = (&'a str, &'a [u8], usize, usize, &'a str, &'a str, &'a str, &'a [u8], usize, usize, usize);

type RefusalRow<'a> = (&'a str, &'a [u8], usize, usize, &'a str, &'a str, Option<(usize, usize)>, CutSymbolRefusal);

fn columns(content: &[u8], start: usize, end: usize) -> (usize, usize) {
    let lines: Vec<_> = content.split_inclusive(|&b| b == b'\n').collect();
    if start == 0 || end < start || end > lines.len() {
        return (0, 0);
    }
    let first = lines[start - 1];
    let last = lines[end - 1];
    let last = last.strip_suffix(b"\n").unwrap_or(last);
    (first.len() - first.trim_ascii_start().len(), last.strip_suffix(b"\r").unwrap_or(last).len())
}

#[test]
fn cut_symbol_success_rows() {
    let rows: [SuccessRow; 18] = [
        ("rust dollar separator", b"let $x = 1;\n", 1, 1, "x", "rust", "let $x = 1;\n", b"", 1, 1, 0),
        ("go doc comment cut", b"package p\n\n// F does.\nfunc F() {}\n", 4, 4, "F", "go", "// F does.\nfunc F() {}\n", b"package p\n\n", 3, 4, 11),
        ("go parted comment kept", b"// about\n\nfunc F() {}\n", 3, 3, "F", "go", "func F() {}\n", b"// about\n\n", 3, 3, 10),
        ("go lone paren", b"import (\n\t\"fmt\"\n)\nfunc F() {}\n", 4, 4, "F", "go", "func F() {}\n", b"import (\n\t\"fmt\"\n)\n", 4, 4, 18),
        ("swift annotation", b"@available(iOS 13, *)\nfunc f() {}\n", 2, 2, "f", "swift", "@available(iOS 13, *)\nfunc f() {}\n", b"", 1, 2, 0),
        ("swift comment skipped", b"let x = 1\n// note\n@objc\nfunc f() {}\n", 4, 4, "f", "swift", "@objc\nfunc f() {}\n", b"let x = 1\n// note\n", 3, 4, 18),
        ("swift CRLF invalid bytes blank", b"func f() {}\r\n\r\n// \xff\r\n", 1, 1, "f", "swift", "func f() {}\r\n", b"\r\n// \xff\r\n", 1, 1, 0),
        ("typescript CRLF invalid bytes blank", b"function f() {}\r\n\r\n// \xff\r\n", 1, 1, "f", "typescript", "function f() {}\r\n", b"\r\n// \xff\r\n", 1, 1, 0),
        ("go CRLF invalid bytes blank", b"func f() {}\r\n\r\n// \xff\r\n", 1, 1, "f", "go", "func f() {}\r\n", b"\r\n// \xff\r\n", 1, 1, 0),
        ("typescript JSDoc cut", b"/** d */\nfunction f() {}\n", 2, 2, "f", "typescript", "/** d */\nfunction f() {}\n", b"", 1, 2, 0),
        ("typescript decorator", b"@Component()\nclass F {}", 2, 2, "F", "typescript", "@Component()\nclass F {}", b"", 1, 2, 0),
        ("tsx decorator", b"@a\nclass F {}", 2, 2, "F", "tsx", "@a\nclass F {}", b"", 1, 2, 0),
        ("python invalid bytes blank", b"def f(): pass\n\n# \xff\n", 1, 1, "f", "python", "def f(): pass\n", b"\n# \xff\n", 1, 1, 0),
        ("rust attributes", b"fn a() {}\n#[test]\n/// docs\nfn b() {\n}\nfn c() {}\n", 4, 5, "b", "rust", "#[test]\n/// docs\nfn b() {\n}\n", b"fn a() {}\nfn c() {}\n", 2, 5, 10),
        ("python decorator", b"x = 1\n@decorator\ndef f():\n    pass\ny = 2\n", 3, 4, "f", "python", "@decorator\ndef f():\n    pass\n", b"x = 1\ny = 2\n", 2, 4, 6),
        ("plain rust", b"fn a() {}\nfn b() {}\nfn c() {}\n", 2, 2, "b", "rust", "fn b() {}\n", b"fn a() {}\nfn c() {}\n", 2, 2, 10),
        ("invalid utf8", b"\xff\nfn b() { \xff }\n\xff\n", 2, 2, "b", "rust", "fn b() { \u{fffd} }\n", b"\xff\n\xff\n", 2, 2, 2),
        ("crlf", b"fn a() {}\r\n#[test]\r\nfn b() {\r\n}\r\nfn c() {}\r\n", 3, 4, "b", "rust", "#[test]\r\nfn b() {\r\n}\r\n", b"fn a() {}\r\nfn c() {}\r\n", 2, 4, 11),
    ];
    let mut failures = Vec::new();
    for (case, content, start, end, name, language, text, kept, first, last, offset) in rows {
        let want = SymbolCut {
            symbol: SymbolLineRange { start_line: first, end_line: last },
            text: text.to_string(),
            removed: RemovedSymbol { content: kept.to_vec(), start_line: first, end_line: last, offset },
        };
        let (start_col, end_col) = columns(content, start, end);
        let actual = cut_symbol(content, start, end, start_col, end_col, name, language);
        if actual != Ok(want.clone()) { failures.push(format!("{case}: expected {want:?}, got {actual:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn cut_symbol_refusal_rows() {
    let rows: [RefusalRow; 9] = [
        ("typescript dollar identifier", b"let $x = 1;\n", 1, 1, "x", "typescript", None, CutSymbolRefusal::Remove(RemoveRefusal::NameNotInRange { name: "x".to_string(), start_line: 1, end_line: 1 })),
        ("go block comment", b"/* a\nb */\nfunc F() {}", 3, 3, "F", "go", None, CutSymbolRefusal::Lines(SymbolLinesRefusal::BlockComment { line: 2 })),
        ("go comment raw string tail", b"const q = `\nSELECT 1\n// x `\nfunc F() {}", 4, 4, "F", "go", None, CutSymbolRefusal::Lines(SymbolLinesRefusal::Unreadable { line: 3 })),
        ("swift parted attribute", b"@MainActor\n\nfunc f() {}\n", 3, 3, "f", "swift", None, CutSymbolRefusal::Lines(SymbolLinesRefusal::PartedRun { line: 1 })),
        ("typescript parted decorator", b"@a\n\nclass F {}", 3, 3, "F", "typescript", None, CutSymbolRefusal::Lines(SymbolLinesRefusal::PartedRun { line: 1 })),
        ("outside", b"fn f() {}\n", 1, 2, "f", "rust", None, CutSymbolRefusal::Lines(SymbolLinesRefusal::OutsideFile { start_line: 1, end_line: 2, line_count: 1 })),
        ("parted", b"#[test]\n\nfn f() {}\n", 3, 3, "f", "rust", None, CutSymbolRefusal::Lines(SymbolLinesRefusal::PartedRun { line: 1 })),
        ("name absent after widening", b"#[test]\nfn f() {}\n", 2, 2, "missing", "rust", None, CutSymbolRefusal::Remove(RemoveRefusal::NameNotInRange { name: "missing".to_string(), start_line: 1, end_line: 2 })),
        ("leading code", b"let a = 1; fn f() {}\n", 1, 1, "f", "rust", Some((11, 20)), CutSymbolRefusal::Lines(SymbolLinesRefusal::OtherCode { line: 1 })),
    ];
    let mut failures = Vec::new();
    for (case, content, start, end, name, language, cols, want) in rows {
        let (start_col, end_col) = cols.unwrap_or_else(|| columns(content, start, end));
        let actual = cut_symbol(content, start, end, start_col, end_col, name, language);
        if actual != Err(want.clone()) { failures.push(format!("{case}: expected {want:?}, got {actual:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
