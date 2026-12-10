use super::{plan_write, PlannedWrite, Refusal};
use edits::{BaseHash, Eol, FileEntry, LinesChanged, Outcome, WriteRequest};

// SHA-256 of the byte literals the rows use.
const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"; // ""
const ONE_TWO_CRLF: &str = "6f4792b265fe72790b344fd3ef5294701d9d087bed9fce815c0f4bbad6d2ed87"; // "one\r\ntwo\r\n"
const NEW_FILE_CRLF: &str = "ab85fe4dd209c217573f2ce3faab9f3b96a88a5a23750d0f62434866557b032c"; // "new\r\nfile\r\n"
const NEW_FILE_LF: &str = "85a1ac24d28e308a16959224d688660ed2e800e2c0b8ccff9741c3c6413cca69"; // "new\nfile\n"
const NOT_UTF8: &str = "6ff31c28bd3e1fb78657aaf43bf59f5a1a61169ff26a0b42022ae3c08269877c"; // "\xff\xfe\n"

fn request(content: &str, base_hash: Option<&str>) -> WriteRequest {
    WriteRequest {
        path: "given/a.txt".to_string(),
        content: content.to_string(),
        base_hash: base_hash.map(|hash| BaseHash::from(hash.to_string())),
        dry_run: false,
    }
}

fn planned(
    bytes: &[u8],
    old_hash: Option<&str>,
    old_chars: u64,
    new_hash: &str,
    lines: Option<(usize, usize)>,
    eol: Eol,
    create: bool,
) -> Result<PlannedWrite, Refusal> {
    Ok(PlannedWrite {
        entry: FileEntry {
            path: "a.txt".to_string(),
            old_hash: old_hash.map(str::to_string),
            new_hash: Some(new_hash.to_string()),
            lines_changed: LinesChanged(lines),
            eol,
        },
        bytes: bytes.to_vec(),
        old_chars,
        create,
    })
}

fn refusal(outcome: Outcome, reason: &str) -> Result<PlannedWrite, Refusal> {
    Err(Refusal { outcome, reason: reason.to_string() })
}

/// A row: its name, the file's current bytes, the request, and the plan or refusal it must give.
type Row<'a> = (&'a str, Option<&'a [u8]>, WriteRequest, Result<PlannedWrite, Refusal>);

#[test]
fn plan_write_guards_then_writes_whole_in_the_files_own_line_ending() {
    let rows: Vec<Row> = vec![
        ("absent creates", None, request("new\nfile\n", Some("absent")),
         planned(b"new\nfile\n", None, 0, NEW_FILE_LF, Some((1, 2)), Eol::Lf, true)),
        ("missing, no base_hash", None, request("new\r\nfile\r\n", None),
         planned(b"new\r\nfile\r\n", None, 0, NEW_FILE_CRLF, Some((1, 2)), Eol::Crlf, false)),
        ("lf content over a crlf file", Some(b"one\r\ntwo\r\n"), request("new\nfile\n", Some(ONE_TWO_CRLF)),
         planned(b"new\r\nfile\r\n", Some(ONE_TWO_CRLF), 10, NEW_FILE_CRLF, Some((1, 2)), Eol::Crlf, false)),
        ("crlf content over an empty file, as given", Some(b""), request("new\r\nfile\r\n", None),
         planned(b"new\r\nfile\r\n", Some(EMPTY), 0, NEW_FILE_CRLF, Some((1, 2)), Eol::Crlf, false)),
        ("over a non-utf-8 file, as given", Some(b"\xff\xfe\n"), request("new\r\nfile\r\n", None),
         planned(b"new\r\nfile\r\n", Some(NOT_UTF8), 3, NEW_FILE_CRLF, Some((1, 2)), Eol::Crlf, false)),
        ("empty content", Some(b"one\r\ntwo\r\n"), request("", None),
         planned(b"", Some(ONE_TWO_CRLF), 10, EMPTY, None, Eol::Lf, false)),
        ("absent over an existing file", Some(b""), request("x", Some("absent")),
         refusal(Outcome::Refused, &format!("The file already exists (hash {EMPTY}), but base_hash absent was given."))),
        ("stale hash", Some(b"one\r\ntwo\r\n"), request("x", Some("0000")),
         refusal(Outcome::Stale, &format!("The file's hash is {ONE_TWO_CRLF}, not the base_hash 0000 that was given."))),
        ("base_hash on a missing file", None, request("x", Some("0000")),
         refusal(Outcome::Stale, "The file does not exist, so it no longer has the base_hash 0000 that was given.")),
    ];
    for (name, current, request, want) in rows {
        assert_eq!(plan_write("a.txt", &request, current), want, "{name}");
    }
}
