// codechi:test zut
use crate::plan_found_symbol::plan_found_symbol;
use crate::{EditSymbolRefusal, EditSymbolRequest, FileEntry, LinesChanged, Outcome, PlannedWrite, RefusalCause};
use files::Eol;
use std::path::Path;
use ting::{FakeTing, FoundSymbol, ParseCheckAnswer, SymbolPlace, SyntaxError};

const LF_ONE: &[u8] = b"fn a() {\n    1\n}\n";
const LF_TWO: &[u8] = b"fn a() {\n    2\n}\n";
const CRLF_ONE: &[u8] = b"fn a() {\r\n    1\r\n}\r\n";
const CRLF_TWO: &[u8] = b"fn a() {\r\n    2\r\n}\r\n";
const LF_ONE_HASH: &str = "c1b881a5ae1507a5c7e086d275c89af7e8de2ba881e17349d0a835ffb6ff6dfd";
const LF_TWO_HASH: &str = "c8f413205aeeb87b118d35366ccd25880222f9fb7f81029c92127505066a2521";
const CRLF_ONE_HASH: &str = "c894412372d2fc20c798129bcc69a166b229b9a172e3d92f22beead9d585b7fe";
const CRLF_TWO_HASH: &str = "5653fd607a2611a533343c511d6b2e9c09677c2d606d886ef0e76894fc37443d";
const NOT_UTF8_HASH: &str = "6ff31c28bd3e1fb78657aaf43bf59f5a1a61169ff26a0b42022ae3c08269877c";
const OLD: &str = "fn a() {\n    1\n}";

fn found(hash: &str, start_line: u32, end_byte: u64) -> FoundSymbol {
    let place = SymbolPlace {
        id: "src/a.rs::a".into(),
        name: "a".into(),
        kind: "function".into(),
        file: "src/a.rs".into(),
        start_line,
        end_line: 3,
        start_byte: 0,
        end_byte,
        hash: hash.into(),
    };
    FoundSymbol { place, source: OLD.into() }
}

fn request(old_source: &str, base_hash: Option<&str>) -> EditSymbolRequest {
    EditSymbolRequest {
        symbol: "a".into(),
        old_source: old_source.into(),
        new_source: "fn a() {\n    2\n}".into(),
        base_hash: base_hash.map(str::to_string),
        dry_run: false,
    }
}

type Want = Result<PlannedWrite, (RefusalCause, Outcome, String)>;
type Row<'a> = (&'a str, FakeTing, FoundSymbol, Option<&'a [u8]>, EditSymbolRequest, Want);

fn planned(bytes: &[u8], hashes: (&str, &str), old_chars: u64, eol: Eol, note: Option<&str>) -> Want {
    let entry = FileEntry {
        path: "src/a.rs".into(),
        old_hash: Some(hashes.0.into()),
        new_hash: Some(hashes.1.into()),
        lines_changed: LinesChanged(Some((1, 3))),
        eol,
    };
    Ok(PlannedWrite { entry, bytes: bytes.to_vec(), old_chars, create: false, note: note.map(str::to_string) })
}

fn refusal(cause: RefusalCause, outcome: Outcome, reason: &str) -> Want {
    Err((cause, outcome, reason.to_string()))
}

#[test]
fn plan_found_symbol_guards_then_replaces_the_span() {
    let lf = found(LF_ONE_HASH, 1, 16);
    let syntax = SyntaxError { line: 2, col: 4, message: "unexpected 2".into() };
    let outside = "the symbol's span from Ting lies outside the file's text; the file may have changed since Ting read it.";
    let mismatch = "the symbol's span from Ting does not start on the line Ting gave, or its byte offsets do not fall on \
                    the file's character boundaries; the file may have changed since Ting read it.";
    let rows: Vec<Row> = vec![
        ("lf file", FakeTing::default(), lf.clone(), Some(LF_ONE), request(OLD, None),
         planned(LF_TWO, (LF_ONE_HASH, LF_TWO_HASH), 17, Eol::Lf, None)),
        ("lf source on a crlf file", FakeTing::default(), found(CRLF_ONE_HASH, 1, 18), Some(CRLF_ONE), request(OLD, None),
         planned(CRLF_TWO, (CRLF_ONE_HASH, CRLF_TWO_HASH), 20, Eol::Crlf, None)),
        ("base_hash differs", FakeTing::default(), lf.clone(), Some(LF_ONE), request(OLD, Some("0000")),
         refusal(RefusalCause::StaleHash, Outcome::Stale, &format!("The file's hash is {LF_ONE_HASH}, not the base_hash 0000 that was given."))),
        ("base_hash on a missing file", FakeTing::default(), lf.clone(), None, request(OLD, Some("0000")),
         refusal(RefusalCause::StaleHash, Outcome::Stale, "The file does not exist, so it no longer has the base_hash 0000 that was given.")),
        ("ting hash differs", FakeTing::default(), found("0000", 1, 16), Some(LF_ONE), request(OLD, None),
         refusal(RefusalCause::IndexBehind, Outcome::Stale, &format!("Code Chi Ting read src/a.rs at hash 0000, but its hash on disk is {LF_ONE_HASH}."))),
        ("base_hash and ting hash differ", FakeTing::default(), found("0000", 1, 16), Some(LF_ONE),
         request(OLD, Some("0000")),
         refusal(RefusalCause::StaleHash, Outcome::Stale, &format!("The file's hash is {LF_ONE_HASH}, not the base_hash 0000 that was given."))),
        ("missing file", FakeTing::default(), lf.clone(), None, request(OLD, None),
         refusal(RefusalCause::FileMissing, Outcome::Stale, &format!("Code Chi Ting read src/a.rs at hash {LF_ONE_HASH}, but it no longer exists on disk."))),
        ("not utf-8", FakeTing::default(), found(NOT_UTF8_HASH, 1, 2), Some(b"\xff\xfe\n"), request(OLD, None),
         refusal(RefusalCause::NotUtf8, Outcome::Refused, "src/a.rs is not UTF-8 text, so edit cannot match the symbol's text in it.")),
        ("old_source differs", FakeTing::default(), lf.clone(), Some(LF_ONE), request("fn a() {\n    9\n}", None),
         refusal(RefusalCause::OldSourceNotFound, Outcome::Refused, "old_source does not match the symbol's text in the file.")),
        ("wrong start_line", FakeTing::default(), found(LF_ONE_HASH, 2, 16), Some(LF_ONE), request(OLD, None),
         refusal(RefusalCause::SpanStale, Outcome::Stale, mismatch)),
        ("span past the end", FakeTing::default(), found(LF_ONE_HASH, 1, 99), Some(LF_ONE), request(OLD, None),
         refusal(RefusalCause::SpanStale, Outcome::Stale, outside)),
        ("would not parse", FakeTing { parse: Some(Ok(ParseCheckAnswer::Errors(vec![syntax]))), ..Default::default() }, lf.clone(),
         Some(LF_ONE), request(OLD, None),
         refusal(RefusalCause::ParseError, Outcome::Refused, "src/a.rs would not parse: line 2, column 4 (column counted from 0 in UTF-16 units): unexpected 2")),
        ("parse check not run", FakeTing { unavailable: true, ..Default::default() }, lf, Some(LF_ONE),
         request(OLD, None),
         planned(LF_TWO, (LF_ONE_HASH, LF_TWO_HASH), 17, Eol::Lf,
                 Some("the parse check was not run: Code Chi Ting does not answer part A"))),
    ];
    for (name, ting, found, current, request, want) in rows {
        let got = match plan_found_symbol(Path::new("/repo"), &request, &found, current, &ting) {
            Ok(plan) => Ok(plan),
            Err(EditSymbolRefusal::Answer { cause, outcome, reason, candidates }) => {
                assert!(candidates.is_empty(), "{name}");
                Err((cause, outcome, reason))
            }
            Err(EditSymbolRefusal::Disk(error)) => panic!("{name}: disk error {error:?}"),
        };
        assert_eq!(got, want, "{name}");
    }
}
