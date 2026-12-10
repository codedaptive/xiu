use crate::lookup::Lookup;
use crate::parse_lookup::parse_lookup;
use crate::symbol_place::SymbolPlace;
use crate::ting_error::TingError;

const H: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[derive(Debug, PartialEq, serde::Deserialize)]
struct Probe {
    id: String,
}

fn dup(start_line: u32, end_line: u32, start_byte: u64, end_byte: u64) -> SymbolPlace {
    SymbolPlace {
        id: "src/lib.rs::dup".to_string(),
        name: "dup".to_string(),
        kind: "function".to_string(),
        file: "src/lib.rs".to_string(),
        start_line,
        end_line,
        start_byte,
        end_byte,
        hash: H.to_string(),
    }
}

#[test]
fn parse_lookup_rows() {
    // `None` expects `Unreadable`.
    let rows: [(&str, String, Option<Lookup<Probe>>); 4] = [
        (
            "not found",
            r#"{"candidates":[],"not_found":"No symbol named \"nope\" in the index."}"#.to_string(),
            Some(Lookup::NotFound { message: r#"No symbol named "nope" in the index."#.to_string() }),
        ),
        (
            "ambiguous, one id twice",
            format!(r#"{{"candidates":[{{"id":"src/lib.rs::dup","name":"dup","kind":"function","file":"src/lib.rs","start_line":2,"end_line":2,"start_byte":10,"end_byte":25,"hash":"{H}"}},{{"id":"src/lib.rs::dup","name":"dup","kind":"function","file":"src/lib.rs","start_line":5,"end_line":5,"start_byte":40,"end_byte":55,"hash":"{H}"}}]}}"#),
            Some(Lookup::Ambiguous(vec![dup(2, 2, 10, 25), dup(5, 5, 40, 55)])),
        ),
        (
            "answered",
            r#"{"id":"src/lib.rs::helper","staleFiles":[],"indexState":[]}"#.to_string(),
            Some(Lookup::Answered(Probe { id: "src/lib.rs::helper".to_string() })),
        ),
        ("malformed", r#"{"id":"#.to_string(), None),
    ];
    for (name, text, expected) in rows {
        match (parse_lookup::<Probe>(&text), expected) {
            (Ok(answer), Some(expected)) => assert_eq!(answer, expected, "row {name}"),
            (Err(TingError::Unreadable { .. }), None) => {}
            (other, expected) => panic!("row {name}: got {other:?}, expected {expected:?}"),
        }
    }
}
