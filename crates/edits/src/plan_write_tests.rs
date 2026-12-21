// codechi:test zut
use crate::{plan_write, BaseHash, FileEntry, FileRefusal, LinesChanged, Outcome, PlannedWrite, WriteRequest};
use files::Eol;
use std::path::Path;
use ting::{FakeTing, ParseCheckAnswer, SyntaxError};

// SHA-256 of the byte literals the rows use.
const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"; // ""
const ONE_TWO_CRLF: &str = "6f4792b265fe72790b344fd3ef5294701d9d087bed9fce815c0f4bbad6d2ed87"; // "one\r\ntwo\r\n"
const NEW_FILE_CRLF: &str = "ab85fe4dd209c217573f2ce3faab9f3b96a88a5a23750d0f62434866557b032c"; // "new\r\nfile\r\n"
const NEW_FILE_LF: &str = "85a1ac24d28e308a16959224d688660ed2e800e2c0b8ccff9741c3c6413cca69"; // "new\nfile\n"
const NOT_UTF8: &str = "6ff31c28bd3e1fb78657aaf43bf59f5a1a61169ff26a0b42022ae3c08269877c"; // "\xff\xfe\n"
const HELLO_ACUTE: &str = "b95becd154aa095f76c4ca47a5aeb8350d6dfcb838404edfc9dae06628de938d"; // "h\xc3\xa9llo\n"

fn request(content: &str, base_hash: Option<&str>) -> WriteRequest {
    WriteRequest {
        path: "given/a.txt".to_string(),
        content: content.to_string(),
        base_hash: base_hash.map(|hash| BaseHash::from(hash.to_string())),
        dry_run: false,
    }
}

/// The plan a row must give: its bytes, old hash, old characters, new hash, changed lines, ending, `create` and
/// parse-check note.
struct Want<'a> {
    bytes: &'a [u8],
    old_hash: Option<&'a str>,
    old_chars: u64,
    new_hash: &'a str,
    lines: Option<(usize, usize)>,
    eol: Eol,
    create: bool,
    note: Option<&'a str>,
}

fn planned(want: Want) -> Result<PlannedWrite, FileRefusal> {
    Ok(PlannedWrite {
        entry: FileEntry {
            path: "a.txt".to_string(),
            old_hash: want.old_hash.map(str::to_string),
            new_hash: Some(want.new_hash.to_string()),
            lines_changed: LinesChanged(want.lines),
            eol: want.eol,
        },
        bytes: want.bytes.to_vec(),
        old_chars: want.old_chars,
        create: want.create,
        note: want.note.map(str::to_string),
    })
}

/// The plan for "new\r\nfile\r\n" written as given or in a CRLF file's ending, not created, the check run.
fn new_file_crlf(old_hash: Option<&str>, old_chars: u64) -> Result<PlannedWrite, FileRefusal> {
    planned(Want {
        bytes: b"new\r\nfile\r\n", old_hash, old_chars, new_hash: NEW_FILE_CRLF, lines: Some((1, 2)), eol: Eol::Crlf,
        create: false, note: None,
    })
}

fn refusal(outcome: Outcome, reason: &str) -> Result<PlannedWrite, FileRefusal> {
    Err(FileRefusal { outcome, reason: reason.to_string() })
}

/// A row: its name, the Ting it asks, the file's current bytes, the request, and the plan or refusal it must give.
type Row<'a> = (&'a str, FakeTing, Option<&'a [u8]>, WriteRequest, Result<PlannedWrite, FileRefusal>);

#[test]
fn plan_write_guards_then_writes_whole_in_the_files_own_line_ending() {
    let syntax = SyntaxError { line: 1, col: 3, message: "unexpected file".to_string() };
    let rows: Vec<Row> = vec![
        ("absent creates", FakeTing::default(), None, request("new\nfile\n", Some("absent")),
         planned(Want {
             bytes: b"new\nfile\n", old_hash: None, old_chars: 0, new_hash: NEW_FILE_LF, lines: Some((1, 2)),
             eol: Eol::Lf, create: true, note: None,
         })),
        ("missing, no base_hash", FakeTing::default(), None, request("new\r\nfile\r\n", None), new_file_crlf(None, 0)),
        ("lf content over a crlf file", FakeTing::default(), Some(b"one\r\ntwo\r\n"),
         request("new\nfile\n", Some(ONE_TWO_CRLF)), new_file_crlf(Some(ONE_TWO_CRLF), 10)),
        ("crlf content over an empty file, as given", FakeTing::default(), Some(b""),
         request("new\r\nfile\r\n", None), new_file_crlf(Some(EMPTY), 0)),
        ("over a non-utf-8 file, as given", FakeTing::default(), Some(b"\xff\xfe\n"),
         request("new\r\nfile\r\n", None), new_file_crlf(Some(NOT_UTF8), 3)),
        // 7 bytes, 6 characters: old_chars counts characters.
        ("over a multi-byte utf-8 file", FakeTing::default(), Some(b"h\xc3\xa9llo\n"),
         request("new\nfile\n", Some(HELLO_ACUTE)),
         planned(Want {
             bytes: b"new\nfile\n", old_hash: Some(HELLO_ACUTE), old_chars: 6, new_hash: NEW_FILE_LF,
             lines: Some((1, 2)), eol: Eol::Lf, create: false, note: None,
         })),
        ("empty content", FakeTing::default(), Some(b"one\r\ntwo\r\n"), request("", None),
         planned(Want {
             bytes: b"", old_hash: Some(ONE_TWO_CRLF), old_chars: 10, new_hash: EMPTY, lines: None, eol: Eol::Lf,
             create: false, note: None,
         })),
        ("absent over an existing file", FakeTing::default(), Some(b""), request("x", Some("absent")),
         refusal(Outcome::Refused, &format!("The file already exists (hash {EMPTY}), but base_hash absent was given."))),
        ("stale hash", FakeTing::default(), Some(b"one\r\ntwo\r\n"), request("x", Some("0000")),
         refusal(Outcome::Stale, &format!("The file's hash is {ONE_TWO_CRLF}, not the base_hash 0000 that was given."))),
        ("base_hash on a missing file", FakeTing::default(), None, request("x", Some("0000")),
         refusal(Outcome::Stale, "The file does not exist, so it no longer has the base_hash 0000 that was given.")),
        ("would not parse", FakeTing { parse: Some(Ok(ParseCheckAnswer::Errors(vec![syntax]))), ..Default::default() }, None,
         request("new\nfile\n", None),
         refusal(Outcome::Refused, "a.txt would not parse: line 1, column 3 (column counted from 0 in UTF-16 units): unexpected file")),
        ("parse check not run", FakeTing { unavailable: true, ..Default::default() }, None,
         request("new\nfile\n", Some("absent")),
         planned(Want {
             bytes: b"new\nfile\n", old_hash: None, old_chars: 0, new_hash: NEW_FILE_LF, lines: Some((1, 2)),
             eol: Eol::Lf, create: true, note: Some("the parse check was not run: Code Chi Ting does not answer part A"),
         })),
    ];
    for (name, ting, current, request, want) in rows {
        assert_eq!(plan_write(Path::new("/repo"), "a.txt", &request, current, &ting), want, "{name}");
    }
}
