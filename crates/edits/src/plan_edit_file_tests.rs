// codechi:test zut
use crate::{plan_edit_file, EditFileRequest, FileEntry, FileRefusal, LinesChanged, Outcome, PlannedWrite, RefusalCause};
use files::Eol;
use std::path::Path;
use ting::{FakeTing, ParseCheckAnswer, SyntaxError};

const A_B_C_LF: &str = "880553fca8fcea94e325ee2cfb48e5a985cc797f39a14cc6d3cedecfeb2ae4d2"; // "a\nb\nc\n"
const A_BIG_B_C_LF: &str = "4c6508965080889a0cd0250e5816021ff3b87c1c95891251f9642b67c42c8137"; // "a\nB\nc\n"
const A_B_C_CRLF: &str = "a21249681e0ce22432ba07ba61791651dffb68e3779d3bd3c1b0348035f23328"; // "a\r\nb\r\nc\r\n"
const A_X_Y_CRLF: &str = "f24795e65cf997403a331fa7078e66e14771303b5d350c8f639909186eaf67bd"; // "a\r\nx\r\ny\r\n"
const A_B_LF: &str = "911169ddaaf146aff539f58c26c489af3b892dff0fe283c1c264c65ae5aa59a2"; // "a\nb\n"
const Z_LF: &str = "c865f6c5ab8d1b0bcd383a5e1e3879d22681c96bf462c269b7581d523fbe70ab"; // "z\n"
const X_X: &str = "3defe166069d53b9aa50308df38c9f4f23939a09d3d8e26a1527290cb36ae6b3"; // "x x\n"
const Y_Y: &str = "efa839e601c72caba3823f1de6914369ec9960023489887e4e6528b3f44c7128"; // "y y\n"
const HELLO_ACUTE: &str = "b95becd154aa095f76c4ca47a5aeb8350d6dfcb838404edfc9dae06628de938d"; // "h\xc3\xa9llo\n"
const HELLO_ACUTE_BIG: &str = "4aecfe3444b64fbbdc3c1934169921bf6b253d18214fea2c035ef86cdeac0518"; // "h\xc3\xa9LLO\n"

fn request(old: &str, new: &str, replace_all: bool, base_hash: Option<&str>) -> EditFileRequest {
    EditFileRequest {
        path: "given/a.txt".to_string(),
        old_string: old.to_string(),
        new_string: new.to_string(),
        replace_all,
        base_hash: base_hash.map(str::to_string),
        dry_run: false,
    }
}

fn planned(
    bytes: &[u8],
    old_hash: &str,
    old_chars: u64,
    new_hash: &str,
    lines: (usize, usize),
    eol: Eol,
) -> Result<PlannedWrite, FileRefusal> {
    noted(bytes, old_hash, old_chars, new_hash, lines, eol, None)
}

fn noted(
    bytes: &[u8],
    old_hash: &str,
    old_chars: u64,
    new_hash: &str,
    lines: (usize, usize),
    eol: Eol,
    note: Option<&str>,
) -> Result<PlannedWrite, FileRefusal> {
    Ok(PlannedWrite {
        entry: FileEntry {
            path: "a.txt".to_string(),
            old_hash: Some(old_hash.to_string()),
            new_hash: Some(new_hash.to_string()),
            lines_changed: LinesChanged(Some(lines)),
            eol,
        },
        bytes: bytes.to_vec(),
        old_chars,
        create: false,
        note: note.map(str::to_string),
    })
}

fn refusal(cause: RefusalCause, outcome: Outcome, reason: &str) -> Result<PlannedWrite, FileRefusal> {
    Err(FileRefusal { cause, outcome, reason: reason.to_string() })
}

type Row<'a> = (&'a str, FakeTing, Option<&'a [u8]>, EditFileRequest, Result<PlannedWrite, FileRefusal>);

#[test]
fn plan_edit_file_guards_then_matches_in_the_files_own_line_ending() {
    let syntax = SyntaxError { line: 2, col: 0, message: "unexpected B".to_string() };
    let rows: Vec<Row> = vec![
        ("lf edit", FakeTing::default(), Some(b"a\nb\nc\n"), request("b", "B", false, None),
         planned(b"a\nB\nc\n", A_B_C_LF, 6, A_BIG_B_C_LF, (2, 2), Eol::Lf)),
        ("matching base_hash", FakeTing::default(), Some(b"a\nb\nc\n"), request("b", "B", false, Some(A_B_C_LF)),
         planned(b"a\nB\nc\n", A_B_C_LF, 6, A_BIG_B_C_LF, (2, 2), Eol::Lf)),
        ("lf strings on a crlf file", FakeTing::default(), Some(b"a\r\nb\r\nc\r\n"), request("b\nc", "x\ny", false, None),
         planned(b"a\r\nx\r\ny\r\n", A_B_C_CRLF, 9, A_X_Y_CRLF, (2, 3), Eol::Crlf)),
        ("crlf strings on an lf file", FakeTing::default(), Some(b"a\nb\n"), request("a\r\nb", "z", false, None),
         planned(b"z\n", A_B_LF, 4, Z_LF, (1, 1), Eol::Lf)),
        ("replace_all", FakeTing::default(), Some(b"x x\n"), request("x", "y", true, None),
         planned(b"y y\n", X_X, 4, Y_Y, (1, 1), Eol::Lf)),
        ("multi-byte utf-8 edit", FakeTing::default(), Some(b"h\xc3\xa9llo\n"), request("llo", "LLO", false, None),
         planned(b"h\xc3\xa9LLO\n", HELLO_ACUTE, 6, HELLO_ACUTE_BIG, (1, 1), Eol::Lf)),
        ("stale hash", FakeTing::default(), Some(b"a\nb\nc\n"), request("b", "B", false, Some("0000")),
         refusal(RefusalCause::StaleHash, Outcome::Stale, &format!("The file's hash is {A_B_C_LF}, not the base_hash 0000 that was given."))),
        ("base_hash on a missing file", FakeTing::default(), None, request("b", "B", false, Some("0000")),
         refusal(RefusalCause::StaleHash, Outcome::Stale, "The file does not exist, so it no longer has the base_hash 0000 that was given.")),
        ("missing file", FakeTing::default(), None, request("b", "B", false, None),
         refusal(RefusalCause::FileMissing, Outcome::Refused, "a.txt does not exist; edit-file changes an existing file, use write to create one.")),
        ("not utf-8", FakeTing::default(), Some(b"\xff\xfe\n"), request("b", "B", false, None),
         refusal(RefusalCause::NotUtf8, Outcome::Refused, "a.txt is not UTF-8 text, so edit-file cannot match text in it.")),
        ("not found", FakeTing::default(), Some(b"a\nb\nc\n"), request("q", "B", false, None),
         refusal(RefusalCause::OldTextNotFound, Outcome::Refused, "old_string was not found in the file.")),
        ("ambiguous", FakeTing::default(), Some(b"x x\n"), request("x", "y", false, None),
         refusal(RefusalCause::OldTextAmbiguous, Outcome::Refused, "old_string was found 2 times; pass replace_all or give more context to match one.")),
        ("empty old_string", FakeTing::default(), Some(b"a\nb\nc\n"), request("", "B", false, None),
         refusal(RefusalCause::OldTextEmpty, Outcome::Refused, "old_string is empty, so there is no text to find.")),
        ("would not parse", FakeTing { parse: Some(Ok(ParseCheckAnswer::Errors(vec![syntax]))), ..Default::default() },
         Some(b"a\nb\nc\n"), request("b", "B", false, None),
         refusal(RefusalCause::ParseError, Outcome::Refused, "a.txt would not parse: line 2, column 0 (column counted from 0 in UTF-16 units): unexpected B")),
        ("parse check not run", FakeTing { unavailable: true, ..Default::default() },
         Some(b"a\nb\nc\n"), request("b", "B", false, None),
         noted(b"a\nB\nc\n", A_B_C_LF, 6, A_BIG_B_C_LF, (2, 2), Eol::Lf,
               Some("the parse check was not run: Code Chi Ting does not answer part A"))),
    ];
    for (name, ting, current, request, want) in rows {
        assert_eq!(plan_edit_file(Path::new("/repo"), "a.txt", &request, current, &ting), want, "{name}");
    }
}
