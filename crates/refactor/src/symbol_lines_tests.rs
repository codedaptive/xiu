// codechi:test zit
use crate::{SymbolLineRange, SymbolLinesRefusal::*, symbol_lines};

fn columns(text: &str, start: usize, end: usize) -> (usize, usize) {
    let lines: Vec<_> = text.lines().collect();
    if start == 0 || end < start || end > lines.len() {
        return (0, 0);
    }
    let first = lines[start - 1];
    (first.len() - first.trim_start().len(), lines[end - 1].len())
}

#[test]
fn accepted_ranges() {
    for (case, lang, text, start, end, first) in [
        ("line one", "rust", "fn f() {\n}\n", 1, 2, 1),
        ("no run", "rust", "fn g() {}\nfn f() {}", 2, 2, 2),
        ("docs", "rust", "/// d\n/// e\nfn f() {}", 3, 3, 1),
        ("attribute", "rust", "#[a] // note\nfn f() {}", 2, 2, 1),
        ("two attributes on one line", "rust", "#[a] #[b]\nfn f() {}", 2, 2, 1),
        ("raw doc attribute", "rust", "#[doc = r\"a\\\"] // note\nfn f() {}", 2, 2, 1),
        ("mixed", "rust", "fn g() {}\n/// d\n#[a]\nfn f() {\n}", 4, 5, 2),
        ("method", "rust", "impl A {\n    #[a]\n    fn f() {}\n}", 3, 3, 2),
        ("kept comment", "rust", "fn g() {}\n// about g\n#[a]\nfn f() {}", 4, 4, 3),
        ("inner", "rust", "#![allow(x)]\nfn f() {}", 2, 2, 2),
        ("inner doc", "rust", "//! d\nfn f() {}", 2, 2, 2),
        ("four slashes", "rust", "//// d\nfn f() {}", 2, 2, 2),
        ("brace", "rust", "}\nfn f() {}", 2, 2, 2),
        ("brace statement", "rust", "};\nfn f() {}", 2, 2, 2),
        ("array statement", "rust", "];\nfn f() {}", 2, 2, 2),
        ("call statement", "rust", "});\nfn f() {}", 2, 2, 2),
        ("same line", "rust", "#[inline] fn f() {}", 1, 1, 1),
        ("crlf", "rust", "#[a]\r\nfn f() {\r\n}\r\n", 2, 3, 1),
        ("short block", "rust", "/* c */\nfn f() {}", 2, 2, 2),
        ("balanced index", "rust", "let a = v[0]\nfn f() {}", 2, 2, 2),
        ("balanced call rust", "rust", "foo(a)\nfn f() {}", 2, 2, 2),
        ("rust char call", "rust", "g(')')\nfn f() {}", 2, 2, 2),
        ("python first", "python", "def f(): pass", 1, 1, 1),
        ("balanced index python", "python", "x = a[0]\ndef f(): pass", 2, 2, 2),
        ("kept comment python", "python", "x = 1\n# c\n@a\ndef f(): pass", 4, 4, 3),
        ("crlf python", "python", "@a\r\ndef f():\r\n    pass\r\n", 2, 3, 1),
        ("balanced call", "python", "x = foo(a) # tail\ndef f(): pass", 2, 2, 2),
        ("decorators", "python", "x = 1\n@a\n@b('#') # d\ndef f(): pass", 4, 4, 2),
        ("class method", "python", "class C:\n    @a\n    def f(): pass", 3, 3, 2),
        ("other first", "go", "func f() {}", 1, 1, 1),
        ("other code", "go", "package p\nfunc f() {}", 2, 2, 2),
        ("other raw comment", "go", "@a\n// note\nfunc f() {}", 3, 3, 3),
        ("nested block on one line", "rust", "/* a /* b */ c */\nfn f() {}\n", 2, 2, 2),
    ] {
        let want = SymbolLineRange { start_line: first, end_line: end };
        let (start_col, end_col) = columns(text, start, end);
        assert_eq!(symbol_lines(text, start, end, start_col, end_col, lang), Ok(want), "{case}");
    }
}

#[test]
fn shared_line_rows() {
    for (case, lang, text, start, end, start_col, end_col, want) in [
        ("typescript leading code", "typescript", "const x = 1; function b() {}", 1, 1, 13, 28, Err(OtherCode { line: 1 })),
        ("rust leading code", "rust", "const X: u8 = 1; fn f() {}", 1, 1, 17, 26, Err(OtherCode { line: 1 })),
        ("python leading code", "python", "x = 1; def f(): pass", 1, 1, 7, 20, Err(OtherCode { line: 1 })),
        ("rust trailing code", "rust", "fn f() {} fn g() {}", 1, 1, 0, 9, Err(OtherCode { line: 1 })),
        ("python trailing code", "python", "def f(): pass; x = 1", 1, 1, 0, 13, Err(OtherCode { line: 1 })),
        ("typescript trailing code", "typescript", "function b() {} const x = 1;", 1, 1, 0, 15, Err(OtherCode { line: 1 })),
        ("multiline trailing code", "rust", "fn f() {\n} fn g() {}", 1, 2, 0, 1, Err(OtherCode { line: 2 })),
        ("rust code after block comment", "rust", "fn f() {} /* c */ x", 1, 1, 0, 9, Err(OtherCode { line: 1 })),
        ("typescript code after block comment", "typescript", "function b() {} /* c */ x", 1, 1, 0, 15, Err(OtherCode { line: 1 })),
        ("both lines share code", "rust", "let x = 1; fn f() {\n} fn g() {}", 1, 2, 11, 1, Err(OtherCode { line: 1 })),
        ("typescript export", "typescript", "export function b() {}", 1, 1, 7, 22, Ok(SymbolLineRange { start_line: 1, end_line: 1 })),
        ("rust scoped visibility", "rust", "pub(crate) fn f() {}", 1, 1, 11, 20, Ok(SymbolLineRange { start_line: 1, end_line: 1 })),
        ("rust outer attribute", "rust", "#[inline] pub fn f() {}", 1, 1, 14, 23, Ok(SymbolLineRange { start_line: 1, end_line: 1 })),
        ("tabbed modifiers", "rust", "\tpub async fn f() {}", 1, 1, 11, 20, Ok(SymbolLineRange { start_line: 1, end_line: 1 })),
        ("rust trailing comment", "rust", "fn f() {} // c", 1, 1, 0, 9, Ok(SymbolLineRange { start_line: 1, end_line: 1 })),
        ("python trailing comment", "python", "def f(): pass  # c", 1, 1, 0, 13, Ok(SymbolLineRange { start_line: 1, end_line: 1 })),
        ("typescript line comment", "typescript", "function b() {} // c", 1, 1, 0, 15, Ok(SymbolLineRange { start_line: 1, end_line: 1 })),
        ("typescript block comment", "typescript", "function b() {} /* c */", 1, 1, 0, 15, Ok(SymbolLineRange { start_line: 1, end_line: 1 })),
        ("comment inside span", "rust", "fn f() {\n    // c\n}", 1, 3, 0, 1, Ok(SymbolLineRange { start_line: 1, end_line: 3 })),
        ("crlf content end", "rust", "fn f() {}\r\n", 1, 1, 0, 9, Ok(SymbolLineRange { start_line: 1, end_line: 1 })),
        ("end column past content", "rust", "fn f() {}\r\n", 1, 1, 0, 99, Ok(SymbolLineRange { start_line: 1, end_line: 1 })),
    ] {
        assert_eq!(symbol_lines(text, start, end, start_col, end_col, lang), want, "{case}");
    }
}

#[test]
fn refused_ranges() {
    for (case, lang, text, start, end, want) in [
        ("blank", "rust", "#[a]\n\nfn f() {}", 3, 3, PartedRun { line: 1 }),
        ("plain", "rust", "#[a]\n// c\nfn f() {}", 3, 3, PartedRun { line: 1 }),
        ("short block", "rust", "/// d\n/* c */\nfn f() {}", 3, 3, PartedRun { line: 1 }),
        ("split", "rust", "#[a]\n\n#[b]\nfn f() {}", 4, 4, PartedRun { line: 1 }),
        ("item", "rust", "#[derive(Clone)] struct A;\nfn f() {}", 2, 2, PartedRun { line: 1 }),
        ("tail", "rust", "#[a(\n)] // c\nfn f() {}", 3, 3, MultiLineAttribute { line: 2 }),
        ("above run", "rust", "#[a(\n)]\n/// d\nfn f() {}", 4, 4, MultiLineAttribute { line: 2 }),
        ("block", "rust", "/* a\nb */\nfn f() {}", 3, 3, BlockComment { line: 2 }),
        ("doc block", "rust", "/** d */\nfn f() {}", 2, 2, BlockComment { line: 1 }),
        ("inner block", "rust", "/*! d */\nfn f() {}", 2, 2, BlockComment { line: 1 }),
        ("rust literal", "rust", "let s = \"open)\nfn f() {}", 2, 2, Unreadable { line: 1 }),
        ("string tail", "rust", "let s = \"a\nb\";\nfn f() {}", 3, 3, Unreadable { line: 2 }),
        ("doc attribute tail", "rust", "#[doc = \"a\nb\"] // note\nfn f() {}", 3, 3, Unreadable { line: 2 }),
        ("open attribute", "rust", "#[doc = \"a\nfn f() {}", 2, 2, Unreadable { line: 1 }),
        ("bracket tail", "rust", "#[a = \"x]\nfn f() {}", 2, 2, Unreadable { line: 1 }),
        ("python string tail", "python", "x = \"a\nb\"\ndef f(): pass", 3, 3, Unreadable { line: 2 }),
        ("decorator gap", "python", "@a\n\ndef f(): pass", 3, 3, PartedRun { line: 1 }),
        ("split python", "python", "@a\n\n@b\ndef f(): pass", 4, 4, PartedRun { line: 1 }),
        ("hash gap", "python", "@a\n# c\ndef f(): pass", 3, 3, PartedRun { line: 1 }),
        ("decorator tail", "python", "@a(\n) # c\ndef f(): pass", 3, 3, MultiLineAttribute { line: 2 }),
        ("python hash tail", "python", "x = \"a#b\")\ndef f(): pass", 2, 2, MultiLineAttribute { line: 1 }),
        ("python char tail", "python", "    'x\\')')\ndef f(): pass", 2, 2, MultiLineAttribute { line: 1 }),
        ("triple", "python", "'''open\ndef f(): pass", 2, 2, Unreadable { line: 1 }),
        ("swift multiline availability", "swift", "@available(\n    iOS 13, *)\nfunc f() {}", 3, 3, MultiLineAttribute { line: 2 }),
        ("override", "go", "@Override\n\nfunc f() {}", 3, 3, Annotation { line: 1 }),
        ("bracket", "go", "[Attr]\nfunc f() {}", 2, 2, Annotation { line: 1 }),
        ("hash", "go", "#[x]\nfunc f() {}", 2, 2, Annotation { line: 1 }),
        ("other tail", "go", "foo)\nfunc f() {}", 2, 2, MultiLineAttribute { line: 1 }),
        ("zero", "go", "f", 0, 1, OutsideFile { start_line: 0, end_line: 1, line_count: 1 }),
        ("reverse", "rust", "a\nb", 2, 1, OutsideFile { start_line: 2, end_line: 1, line_count: 2 }),
        ("past", "python", "f\n", 1, 2, OutsideFile { start_line: 1, end_line: 2, line_count: 1 }),
    ] {
        let (start_col, end_col) = columns(text, start, end);
        assert_eq!(symbol_lines(text, start, end, start_col, end_col, lang), Err(want), "{case}");
    }
}
