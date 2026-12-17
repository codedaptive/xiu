// codechi:test zit
use crate::file_symbol::FileSymbol;
use crate::file_symbols::FileSymbols;
use crate::parse_symbols_in::parse_symbols_in;
use crate::symbols_in_answer::SymbolsInAnswer;
use crate::ting_error::TingError;

const H: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[test]
fn parse_symbols_in_rows() {
    let found = SymbolsInAnswer::Found(FileSymbols {
        file: "src/lib.rs".to_string(),
        hash: H.to_string(),
        symbols: vec![
            FileSymbol {
                id: "src/lib.rs::a".to_string(),
                name: "a".to_string(),
                kind: "function".to_string(),
                start_line: 1,
                end_line: 1,
                start_byte: 0,
                end_byte: 10,
            },
            FileSymbol {
                id: "src/lib.rs::B".to_string(),
                name: "B".to_string(),
                kind: "struct".to_string(),
                start_line: 3,
                end_line: 6,
                start_byte: 12,
                end_byte: 50,
            },
        ],
    });
    let symbols = r#"[{"id":"src/lib.rs::a","name":"a","kind":"function","start_line":1,"end_line":1,"start_byte":0,"end_byte":10},{"id":"src/lib.rs::B","name":"B","kind":"struct","start_line":3,"end_line":6,"start_byte":12,"end_byte":50,"file":"src/lib.rs"}]"#;
    // `None` expects `Unreadable`.
    let rows: [(&str, String, Option<SymbolsInAnswer>); 8] = [
        (
            "found",
            format!(r#"{{"file":"src/lib.rs","hash":"{H}","symbols":{symbols},"indexState":[]}}"#),
            Some(found.clone()),
        ),
        (
            "unknown keys ignored",
            format!(r#"{{"staleFiles":["src/x.rs"],"other":1,"file":"src/lib.rs","hash":"{H}","symbols":{symbols}}}"#),
            Some(found),
        ),
        (
            "not found without file and hash",
            r#"{"symbols":[],"not_found":"no file src/missing.rs"}"#.to_string(),
            Some(SymbolsInAnswer::NotFound { message: "no file src/missing.rs".to_string() }),
        ),
        ("stale", format!(r#"{{"stale":true,"hash":"{H}"}}"#), Some(SymbolsInAnswer::Stale { hash: H.to_string() })),
        (
            "stale with extra keys and no lines",
            format!(r#"{{"stale":true,"hash":"{H}","file":"src/lib.rs","symbols":[{{"id":"x"}}],"indexState":[]}}"#),
            Some(SymbolsInAnswer::Stale { hash: H.to_string() }),
        ),
        ("stale without hash", r#"{"stale":true,"file":"src/lib.rs"}"#.to_string(), None),
        ("found missing hash", format!(r#"{{"file":"src/lib.rs","symbols":{symbols}}}"#), None),
        ("malformed", r#"{"symbols":[{"#.to_string(), None),
    ];
    for (name, text, expected) in rows {
        match (parse_symbols_in(&text), expected) {
            (Ok(answer), Some(expected)) => assert_eq!(answer, expected, "row {name}"),
            (Err(TingError::Unreadable { .. }), None) => {}
            (other, expected) => panic!("row {name}: got {other:?}, expected {expected:?}"),
        }
    }
}
