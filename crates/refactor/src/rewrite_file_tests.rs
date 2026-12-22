// codechi:test zit
use crate::file_rewrite::FileRewrite;
use crate::place::Place;
use crate::place_kind::PlaceKind::{self, Definition, Import, TestName, Use};
use crate::refusal::Refusal;
use crate::rewrite_file::rewrite_file;

/// The place on `text`, found as part of the first `needle` in `src`.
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

/// A case label, the input, its places, and the answer expected for `Get` to `Fetch`.
type Row = (&'static str, &'static str, Vec<Place>, Result<FileRewrite, Refusal>);

#[test]
fn rewrite_file_rows() {
    let rust =
        "use crate::Get;\npub struct Get;\nstruct GetUser;\nfn make() -> Get { Get }\n#[test]\nfn test_Get_works() {}\n";
    let python =
        "from m import Get\n\nclass Get:\n    pass\n\nclass GetUser:\n    pass\n\ndef test_Get():\n    assert Get()\n";
    let unverified_call = Place { start_byte: 7, end_byte: 10, kind: Use, verified: false };
    let target_refused = "the target text at line 2 is not `Get`";
    let rows: [Row; 8] = [
        (
            "A14 Rust",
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
            "A14 Python",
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
        ("A16 unverified untouched", "Get();\nGet();\n", vec![unverified_call, verified(0, 3, Use)],
            rewritten("Fetch();\nGet();\n", &[1], vec![unverified_call])),
        ("CRLF kept", "struct Get;\r\nfn f() -> Get {}\r\n", vec![verified(7, 10, Definition), verified(23, 26, Use)],
            rewritten("struct Fetch;\r\nfn f() -> Fetch {}\r\n", &[1, 2], vec![])),
        ("identifier character after refused", "Get();\nstruct GetUser;\n", vec![verified(14, 17, Definition)],
            refused(verified(14, 17, Definition), 2, target_refused)),
        ("other text refused", "Get();\nstruct Got;\n", vec![verified(14, 17, Definition)],
            refused(verified(14, 17, Definition), 2, target_refused)),
        ("test name without the whole word refused", "fn test_GetUser() {}\n", vec![verified(3, 15, TestName)],
            refused(verified(3, 15, TestName), 1, "the test name at line 1 does not contain `Get` as a whole word")),
        ("overlap refused", "Get();\n", vec![verified(0, 3, Use), verified(1, 3, Use)],
            refused(verified(1, 3, Use), 1, "the places at line 1 overlap: bytes 0..3 (use, verified) and bytes 1..3 (use, verified)")),
    ];
    for (case, src, places, expected) in rows {
        assert_eq!(rewrite_file(src.as_bytes(), "Get", "Fetch", &places), expected, "{case}");
    }
}
