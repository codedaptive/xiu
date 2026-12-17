// codechi:test zit
use crate::call_site::CallSite;
use crate::completeness::Completeness;
use crate::completeness_reason::CompletenessReason;
use crate::file_hash::FileHash;
use crate::inline_check_answer::InlineCheckAnswer;
use crate::inline_check_lookup::InlineCheckLookup;
use crate::inline_param::InlineParam;
use crate::inline_verdict::InlineVerdict;
use crate::lookup::Lookup;
use crate::parse_inline_check::parse_inline_check;
use crate::place_kind::PlaceKind;
use crate::reason_kind::ReasonKind;
use crate::refusal_reason::RefusalReason;
use crate::symbol_place::SymbolPlace;
use crate::ting_error::TingError;

const H: &str = "cb85d1c511d7115843c83db9891fad4243bd061d4ccf328248783276c1584628";

fn site(line: u32, col: u32, end_col: u32, side_effects: bool, kind: Option<PlaceKind>) -> CallSite {
    CallSite { file: "src/lib.rs".to_string(), line, col, end_col, verified: true, side_effects, kind }
}

fn not_indexed() -> Option<Completeness> {
    Some(Completeness {
        complete: false,
        reasons: vec![CompletenessReason { kind: ReasonKind::NotIndexed, detail: "1 file not in the index".to_string() }],
    })
}

fn checked(id: &str, verdict: InlineVerdict, call_sites: Vec<CallSite>, files: Vec<FileHash>, completeness: Option<Completeness>) -> InlineCheckLookup {
    InlineCheckLookup::Checked(Lookup::Answered(InlineCheckAnswer { id: id.to_string(), verdict, call_sites, files, completeness }))
}

fn lib(hash: Option<&str>, stale: bool) -> Vec<FileHash> {
    vec![FileHash { file: "src/lib.rs".to_string(), hash: hash.map(str::to_string), stale }]
}

fn plus_one(start_line: u32, start_byte: u64, end_byte: u64) -> SymbolPlace {
    SymbolPlace {
        id: "src/lib.rs::plus_one".to_string(),
        name: "plus_one".to_string(),
        kind: "function".to_string(),
        file: "src/lib.rs".to_string(),
        start_line,
        end_line: start_line,
        start_byte,
        end_byte,
        hash: H.to_string(),
    }
}

#[test]
fn parse_inline_check_rows() {
    // `None` expects `Unreadable`.
    let rows: [(&str, String, Option<InlineCheckLookup>); 11] = [
        (
            "inlinable, one stale file, a call site of kind use",
            r#"{"id":"src/lib.rs::plus_one","inlinable":true,"body":"x + 1","params":[{"name":"x","text":"x: i32"}],"call_sites":[{"file":"src/lib.rs","line":11,"col":44,"end_col":52,"verified":true,"side_effects":false,"kind":"use"}],"files":[{"file":"src/lib.rs","hash":null,"stale":true}],"completeness":{"complete":false,"reasons":[{"kind":"not-indexed","detail":"1 file not in the index"}]},"indexState":[]}"#.to_string(),
            Some(checked(
                "src/lib.rs::plus_one",
                InlineVerdict::Inlinable { body: "x + 1".to_string(), params: vec![InlineParam { name: Some("x".to_string()), text: "x: i32".to_string() }] },
                vec![site(11, 44, 52, false, Some(PlaceKind::Use))],
                lib(None, true),
                not_indexed(),
            )),
        ),
        (
            "refused, a call site with side effects and no kind",
            format!(r#"{{"id":"src/lib.rs::plus_one","inlinable":false,"reason":"side-effect-arg","call_sites":[{{"file":"src/lib.rs","line":9,"col":44,"end_col":52,"verified":true,"side_effects":true}}],"files":[{{"file":"src/lib.rs","hash":"{H}","stale":false}}],"completeness":{{"complete":false,"reasons":[{{"kind":"not-indexed","detail":"1 file not in the index"}}]}}}}"#),
            Some(checked(
                "src/lib.rs::plus_one",
                InlineVerdict::Refused { reason: RefusalReason::SideEffectArg },
                vec![site(9, 44, 52, true, None)],
                lib(Some(H), false),
                not_indexed(),
            )),
        ),
        (
            "completeness absent",
            format!(r#"{{"id":"src/lib.rs::spawner","inlinable":false,"reason":"spawn","call_sites":[],"files":[{{"file":"src/lib.rs","hash":"{H}","stale":false}}]}}"#),
            Some(checked("src/lib.rs::spawner", InlineVerdict::Refused { reason: RefusalReason::Spawn }, vec![], lib(Some(H), false), None)),
        ),
        (
            "stale",
            format!(r#"{{"id":"src/lib.rs::plus_one","stale":true,"hash":"{H}","indexState":[]}}"#),
            Some(InlineCheckLookup::Stale { hash: H.to_string() }),
        ),
        (
            "unsupported struct",
            r#"{"id":"src/lib.rs::Thing","unsupported":"Thing is a struct, not a function or method.","indexState":[]}"#.to_string(),
            Some(InlineCheckLookup::Unsupported {
                id: Some("src/lib.rs::Thing".to_string()),
                reason: "Thing is a struct, not a function or method.".to_string(),
            }),
        ),
        (
            "unsupported language",
            r#"{"unsupported":"not supported for go yet","indexState":[]}"#.to_string(),
            Some(InlineCheckLookup::Unsupported { id: None, reason: "not supported for go yet".to_string() }),
        ),
        (
            "inlinable, a pattern parameter with name null",
            r#"{"id":"lib.rs::pat","inlinable":true,"body":"a + b","params":[{"name":null,"text":"(a, b): (i32, i32)"}],"call_sites":[],"files":[]}"#.to_string(),
            Some(checked(
                "lib.rs::pat",
                InlineVerdict::Inlinable { body: "a + b".to_string(), params: vec![InlineParam { name: None, text: "(a, b): (i32, i32)".to_string() }] },
                vec![],
                vec![],
                None,
            )),
        ),
        (
            "not found",
            r#"{"candidates":[],"not_found":"No symbol named \"nope_nothing\" in the index."}"#.to_string(),
            Some(InlineCheckLookup::Checked(Lookup::NotFound { message: r#"No symbol named "nope_nothing" in the index."#.to_string() })),
        ),
        (
            "ambiguous",
            format!(r#"{{"candidates":[{{"id":"src/lib.rs::plus_one","name":"plus_one","kind":"function","file":"src/lib.rs","start_line":5,"end_line":5,"start_byte":98,"end_byte":138,"hash":"{H}"}},{{"id":"src/lib.rs::plus_one","name":"plus_one","kind":"function","file":"src/lib.rs","start_line":10,"end_line":10,"start_byte":387,"end_byte":427,"hash":"{H}"}}]}}"#),
            Some(InlineCheckLookup::Checked(Lookup::Ambiguous(vec![plus_one(5, 98, 138), plus_one(10, 387, 427)]))),
        ),
        ("malformed", r#"{"id":"#.to_string(), None),
        (
            "inlinable without body",
            r#"{"id":"src/lib.rs::plus_one","inlinable":true,"params":[],"call_sites":[],"files":[]}"#.to_string(),
            None,
        ),
    ];
    for (name, text, expected) in rows {
        match (parse_inline_check(&text), expected) {
            (Ok(answer), Some(expected)) => assert_eq!(answer, expected, "row {name}"),
            (Err(TingError::Unreadable { .. }), None) => {}
            (other, expected) => panic!("row {name}: got {other:?}, expected {expected:?}"),
        }
    }
}
