// codechi:test zut
use crate::file_rewrite::FileRewrite;
use crate::place::Place;
use ting::PlaceKind::{self, Definition, Import, TestName, Use};
use crate::refusal::Refusal;
use crate::rewrite_file::rewrite_file;

fn at(src: &str, needle: &str, text: &str, kind: PlaceKind, verified: bool) -> Place {
    let start = src.find(needle).expect("needle in src") + needle.find(text).expect("text in needle");
    Place { start_byte: start, end_byte: start + text.len(), kind, verified }
}

fn verified(start_byte: usize, end_byte: usize, kind: PlaceKind) -> Place {
    Place { start_byte, end_byte, kind, verified: true }
}

fn rewritten(content: &str, lines_changed: &[usize], unverified: Vec<Place>) -> Result<FileRewrite, Refusal> {
    Ok(FileRewrite { content: content.as_bytes().to_vec(), lines_changed: lines_changed.to_vec(), unverified })
}

fn refused(place: Place, line: usize, reason: &str) -> Result<FileRewrite, Refusal> {
    Err(Refusal { place, line, reason: reason.to_string() })
}

type Row = (&'static str, &'static str, &'static str, &'static str, &'static str, Vec<Place>, Result<FileRewrite, Refusal>);

#[test]
fn rewrite_file_rows() {
    let rust =
        "use crate::Get;\npub struct Get;\nstruct GetUser;\nfn make() -> Get { Get }\n#[test]\nfn test_Get_works() {}\n";
    let python =
        "from m import Get\n\nclass Get:\n    pass\n\nclass GetUser:\n    pass\n\ndef test_Get():\n    assert Get()\n";
    let unverified_call = Place { start_byte: 7, end_byte: 10, kind: Use, verified: false };
    let target_refused = "the target text at line 2 is not `Get`";
    let swift = "struct Get {}\r\nlet x: Get = Get()\r\n";
    let ts = "import { Get } from \"./m\";\r\nclass Get {}\r\nlet x: Get = new Get();\r\n";
    let go = "package p\r\ntype Get struct{}\r\nvar x Get = Get{}\r\n";
    let dollar = "let $x = 1;\nlet x = $x + x;\n";
    let rows: [Row; 15] = [
        ("Swift CRLF", "Get", "Fetch", "swift", swift, vec![at(swift, "struct Get", "Get", Definition, true), at(swift, ": Get", "Get", Use, true), at(swift, "= Get", "Get", Use, true)], rewritten("struct Fetch {}\r\nlet x: Fetch = Fetch()\r\n", &[1, 2], vec![])),
        ("TypeScript import CRLF", "Get", "Fetch", "typescript", ts, vec![at(ts, "{ Get }", "Get", Import, true), at(ts, "class Get", "Get", Definition, true), at(ts, ": Get", "Get", Use, true), at(ts, "new Get", "Get", Use, true)], rewritten("import { Fetch } from \"./m\";\r\nclass Fetch {}\r\nlet x: Fetch = new Fetch();\r\n", &[1, 2, 3], vec![])),
        ("Go local type CRLF", "Get", "Fetch", "go", go, vec![at(go, "type Get", "Get", Definition, true), at(go, "x Get", "Get", Use, true), at(go, "= Get", "Get", Use, true)], rewritten("package p\r\ntype Fetch struct{}\r\nvar x Fetch = Fetch{}\r\n", &[2, 3], vec![])),
        (
            "A14 Rust", "Get", "Fetch", "rust",
            rust,
            vec![
                at(rust, "crate::Get", "Get", Import, true),
                at(rust, "struct Get;", "Get", Definition, true),
                at(rust, "-> Get", "Get", Use, true),
                at(rust, "{ Get", "Get", Use, true),
                at(rust, "test_Get_works", "test_Get_works", TestName, false),
            ],
            rewritten(
                "use crate::Fetch;\npub struct Fetch;\nstruct GetUser;\nfn make() -> Fetch { Fetch }\n#[test]\nfn test_Fetch_works() {}\n",
                &[1, 2, 4, 6],
                vec![],
            ),
        ),
        (
            "A14 Python", "Get", "Fetch", "python",
            python,
            vec![
                at(python, "import Get", "Get", Import, true),
                at(python, "class Get:", "Get", Definition, true),
                at(python, "test_Get", "test_Get", TestName, true),
                at(python, "assert Get", "Get", Use, true),
            ],
            rewritten(
                "from m import Fetch\n\nclass Fetch:\n    pass\n\nclass GetUser:\n    pass\n\ndef test_Fetch():\n    assert Fetch()\n",
                &[1, 3, 9, 10],
                vec![],
            ),
        ),
        ("A16 unverified untouched", "Get", "Fetch", "rust", "Get();\nGet();\n", vec![unverified_call, verified(0, 3, Use)],
            rewritten("Fetch();\nGet();\n", &[1], vec![unverified_call])),
        ("CRLF kept", "Get", "Fetch", "rust", "struct Get;\r\nfn f() -> Get {}\r\n", vec![verified(7, 10, Definition), verified(23, 26, Use)],
            rewritten("struct Fetch;\r\nfn f() -> Fetch {}\r\n", &[1, 2], vec![])),
        ("identifier character after refused", "Get", "Fetch", "rust", "Get();\nstruct GetUser;\n", vec![verified(14, 17, Definition)],
            refused(verified(14, 17, Definition), 2, target_refused)),
        ("other text refused", "Get", "Fetch", "rust", "Get();\nstruct Got;\n", vec![verified(14, 17, Definition)],
            refused(verified(14, 17, Definition), 2, target_refused)),
        ("test name without the whole word refused", "Get", "Fetch", "rust", "fn test_GetUser() {}\n", vec![verified(3, 15, TestName)],
            refused(verified(3, 15, TestName), 1, "the test name at line 1 does not contain `Get` as a whole word")),
        ("overlap refused", "Get", "Fetch", "rust", "Get();\n", vec![verified(0, 3, Use), verified(1, 3, Use)],
            refused(verified(1, 3, Use), 1, "the places at line 1 overlap: bytes 0..3 (use, verified) and bytes 1..3 (use, verified)")),
        ("typescript bare x", "x", "y", "typescript", dollar, vec![verified(16, 17, Definition), verified(25, 26, Use)],
            rewritten("let $x = 1;\nlet y = $x + y;\n", &[2], vec![])),
        ("typescript dollar x", "$x", "$y", "typescript", dollar, vec![verified(4, 6, Definition), verified(20, 22, Use)],
            rewritten("let $y = 1;\nlet x = $y + x;\n", &[1, 2], vec![])),
        ("typescript x inside dollar x", "x", "y", "typescript", dollar, vec![verified(5, 6, Definition)],
            refused(verified(5, 6, Definition), 1, "the target text at line 1 is not `x`")),
        ("rust x after dollar", "x", "y", "rust", dollar, vec![verified(5, 6, Definition)],
            rewritten("let $y = 1;\nlet x = $x + x;\n", &[1], vec![])),
    ];
    for (case, old, new, language, src, places, expected) in rows {
        assert_eq!(rewrite_file(src.as_bytes(), old, new, &places, language), expected, "{case}");
    }
}
