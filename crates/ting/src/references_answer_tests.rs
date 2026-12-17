// codechi:test zit
use crate::completeness::Completeness;
use crate::completeness_reason::CompletenessReason;
use crate::file_hash::FileHash;
use crate::lookup::Lookup;
use crate::parse_lookup::parse_lookup;
use crate::place_kind::PlaceKind;
use crate::reason_kind::ReasonKind;
use crate::reference_place::ReferencePlace;
use crate::references_answer::ReferencesAnswer;

const H: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn place(line: u32, col: u32, end_col: u32, kind: PlaceKind, verified: bool) -> ReferencePlace {
    ReferencePlace { file: "src/lib.rs".to_string(), line, col, end_col, kind, verified }
}

fn file(name: &str, hash: Option<&str>, stale: bool) -> FileHash {
    FileHash { file: name.to_string(), hash: hash.map(str::to_string), stale }
}

fn answer(places: Vec<ReferencePlace>, files: Vec<FileHash>, completeness: Completeness) -> ReferencesAnswer {
    ReferencesAnswer { id: "src/lib.rs::helper".to_string(), places, files, completeness }
}

#[test]
fn references_answer_rows() {
    let complete = || Completeness { complete: true, reasons: vec![] };
    let rows: [(&str, String, ReferencesAnswer); 5] = [
        (
            "four kinds, one unverified, unknown keys ignored",
            format!(r#"{{"id":"src/lib.rs::helper","places":[{{"file":"src/lib.rs","line":4,"col":3,"end_col":9,"kind":"definition","verified":true}},{{"file":"src/lib.rs","line":6,"col":4,"end_col":10,"kind":"use","verified":true}},{{"file":"src/lib.rs","line":1,"col":13,"end_col":19,"kind":"import","verified":false}},{{"file":"src/lib.rs","line":11,"col":7,"end_col":19,"kind":"test-name","verified":true}}],"files":[{{"file":"src/lib.rs","hash":"{H}","stale":false}}],"completeness":{{"complete":true,"reasons":[]}},"staleFiles":[],"indexState":[{{"root":"."}}]}}"#),
            answer(
                vec![
                    place(4, 3, 9, PlaceKind::Definition, true),
                    place(6, 4, 10, PlaceKind::Use, true),
                    place(1, 13, 19, PlaceKind::Import, false),
                    place(11, 7, 19, PlaceKind::TestName, true),
                ],
                vec![file("src/lib.rs", Some(H), false)],
                complete(),
            ),
        ),
        (
            "stale file listed, no places",
            format!(r#"{{"id":"src/lib.rs::helper","places":[],"files":[{{"file":"src/lib.rs","hash":"{H}","stale":true}}],"completeness":{{"complete":true}}}}"#),
            answer(vec![], vec![file("src/lib.rs", Some(H), true)], complete()),
        ),
        (
            "deleted file has a null hash",
            r#"{"id":"src/lib.rs::helper","places":[],"files":[{"file":"src/gone.rs","hash":null,"stale":true}],"completeness":{"complete":true,"reasons":[]}}"#.to_string(),
            answer(vec![], vec![file("src/gone.rs", None, true)], complete()),
        ),
        (
            "incomplete with a known and an unknown reason",
            r#"{"id":"src/lib.rs::helper","places":[],"files":[],"completeness":{"complete":false,"reasons":[{"kind":"not-indexed","detail":"Cargo.toml"},{"kind":"cut-short","detail":"limit 500"}]}}"#.to_string(),
            answer(
                vec![],
                vec![],
                Completeness {
                    complete: false,
                    reasons: vec![
                        CompletenessReason { kind: ReasonKind::NotIndexed, detail: "Cargo.toml".to_string() },
                        CompletenessReason { kind: ReasonKind::Other("cut-short".to_string()), detail: "limit 500".to_string() },
                    ],
                },
            ),
        ),
        (
            "staleFiles is not the marker",
            format!(r#"{{"id":"src/lib.rs::helper","places":[],"files":[{{"file":"src/lib.rs","hash":"{H}","stale":false}}],"completeness":{{"complete":true,"reasons":[]}},"staleFiles":["src/lib.rs"]}}"#),
            answer(vec![], vec![file("src/lib.rs", Some(H), false)], complete()),
        ),
    ];
    for (name, text, expected) in rows {
        assert_eq!(parse_lookup::<ReferencesAnswer>(&text), Ok(Lookup::Answered(expected)), "row {name}");
    }
}
