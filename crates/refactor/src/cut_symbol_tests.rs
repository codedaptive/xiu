// codechi:test zit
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
        let (start_col, end_col) = columns(content, start, end);
        assert_eq!(cut_symbol(content, start, end, start_col, end_col, name, language), Ok(want), "{case}");
    }
}

#[test]
fn cut_symbol_refusal_rows() {
    let rows: [RefusalRow; 6] = [
        ("swift annotation", b"@available(iOS 13, *)\nfunc f() {}", 2, 2, "f", "swift", None, CutSymbolRefusal::Lines(SymbolLinesRefusal::Annotation { line: 1 })),
        ("typescript decorator", b"@Component()\nclass F {}", 2, 2, "F", "typescript", None, CutSymbolRefusal::Lines(SymbolLinesRefusal::Annotation { line: 1 })),
        ("outside", b"fn f() {}\n", 1, 2, "f", "rust", None, CutSymbolRefusal::Lines(SymbolLinesRefusal::OutsideFile { start_line: 1, end_line: 2, line_count: 1 })),
        ("parted", b"#[test]\n\nfn f() {}\n", 3, 3, "f", "rust", None, CutSymbolRefusal::Lines(SymbolLinesRefusal::PartedRun { line: 1 })),
        ("name absent after widening", b"#[test]\nfn f() {}\n", 2, 2, "missing", "rust", None, CutSymbolRefusal::Remove(RemoveRefusal::NameNotInRange { name: "missing".to_string(), start_line: 1, end_line: 2 })),
        ("leading code", b"let a = 1; fn f() {}\n", 1, 1, "f", "rust", Some((11, 20)), CutSymbolRefusal::Lines(SymbolLinesRefusal::OtherCode { line: 1 })),
    ];
    for (case, content, start, end, name, language, cols, want) in rows {
        let (start_col, end_col) = cols.unwrap_or_else(|| columns(content, start, end));
        assert_eq!(cut_symbol(content, start, end, start_col, end_col, name, language), Err(want), "{case}");
    }
}
