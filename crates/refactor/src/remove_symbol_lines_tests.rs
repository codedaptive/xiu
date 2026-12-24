// codechi:test zut
use crate::{remove_symbol_lines, RemoveRefusal, RemovedSymbol};

type Row<'a, T> = (&'a str, &'a [u8], usize, usize, &'a str, T);

#[test]
fn remove_symbol_lines_removes_rows() {
    let rows: [Row<(&[u8], usize)>; 12] = [
        ("swift CRLF invalid bytes blank", b"func f() {}\r\n\r\n// \xff\r\n", 1, 1, "f", (b"\r\n// \xff\r\n", 0)),
        ("typescript CRLF invalid bytes blank", b"function f() {}\r\n\r\n// \xff\r\n", 1, 1, "f", (b"\r\n// \xff\r\n", 0)),
        ("go CRLF invalid bytes blank", b"func f() {}\r\n\r\n// \xff\r\n", 1, 1, "f", (b"\r\n// \xff\r\n", 0)),
        ("python invalid bytes blank", b"def f(): pass\n\n# \xff\n", 1, 1, "f", (b"\n# \xff\n", 0)),
        ("middle", b"fn a() {}\nfn b() {\n}\nfn c() {}\n", 2, 3, "b", (b"fn a() {}\nfn c() {}\n", 10)),
        ("first", b"fn a() {}\nfn b() {}\n", 1, 1, "a", (b"fn b() {}\n", 0)),
        ("last", b"fn a() {}\nfn b() {}\n", 2, 2, "b", (b"fn a() {}\n", 10)),
        ("no final newline, last", b"fn a() {}\nfn b() {}", 2, 2, "b", (b"fn a() {}\n", 10)),
        ("no final newline, middle", b"fn a() {}\nfn b() {}\nfn c() {}", 2, 2, "b", (b"fn a() {}\nfn c() {}", 10)),
        ("crlf kept", b"fn a() {}\r\nfn b() {\r\n}\r\nfn c() {}\r\n", 2, 3, "b", (b"fn a() {}\r\nfn c() {}\r\n", 11)),
        ("blank lines kept", b"fn a() {}\n\nfn b() {}\n\nfn c() {}\n", 3, 3, "b", (b"fn a() {}\n\n\nfn c() {}\n", 11)),
        ("whole file", b"fn b() {}\n", 1, 1, "b", (b"", 0)),
    ];
    for (case, content, start_line, end_line, name, (expected, offset)) in rows {
        let removed = remove_symbol_lines(content, start_line, end_line, name, false);
        let want = RemovedSymbol {
            content: expected.to_vec(),
            start_line,
            end_line,
            offset,
        };
        assert_eq!(removed, Ok(want), "{case}");
    }
}

#[test]
fn remove_symbol_lines_refusal_rows() {
    let not_in = |name: &str, start_line, end_line| RemoveRefusal::NameNotInRange {
        name: name.to_string(),
        start_line,
        end_line,
    };
    let file: &[u8] = b"fn foobar() {}\nfn _foo() {}\nfn foo() {}\n";
    let rows: [Row<RemoveRefusal>; 8] = [
        ("end before start", file, 3, 2, "foo", RemoveRefusal::EmptyRange { start_line: 3, end_line: 2 }),
        ("start 0", file, 0, 1, "foo", RemoveRefusal::OutsideFile { start_line: 0, end_line: 1, line_count: 3 }),
        ("end past file", file, 3, 4, "foo", RemoveRefusal::OutsideFile { start_line: 3, end_line: 4, line_count: 3 }),
        ("empty content", b"", 1, 1, "foo", RemoveRefusal::OutsideFile { start_line: 1, end_line: 1, line_count: 0 }),
        ("name absent", file, 3, 3, "bar", not_in("bar", 3, 3)),
        ("only in foobar", file, 1, 1, "foo", not_in("foo", 1, 1)),
        ("only in _foo", file, 2, 2, "foo", not_in("foo", 2, 2)),
        ("empty name", file, 1, 3, "", not_in("", 1, 3)),
    ];
    let rows = rows.into_iter().map(|(case, content, start, end, name, expected)| {
        (case, content, start, end, name, false, expected)
    }).chain([("dollar joins", b"let $x = 1;\n".as_slice(), 1, 1, "x", true, not_in("x", 1, 1))]);
    for (case, content, start_line, end_line, name, dollar, expected) in rows {
        assert_eq!(remove_symbol_lines(content, start_line, end_line, name, dollar), Err(expected), "{case}");
    }
}
