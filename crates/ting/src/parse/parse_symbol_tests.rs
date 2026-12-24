// codechi:test zut
use crate::found_symbol::FoundSymbol;
use crate::parse::parse_symbol;
use crate::symbol_answer::SymbolAnswer;
use crate::symbol_place::SymbolPlace;
use crate::ting_error::TingError;

const H: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn place(id: &str, file: &str, start_line: u32, end_line: u32, start_byte: u64, end_byte: u64) -> SymbolPlace {
    SymbolPlace {
        id: id.to_string(),
        name: "check".to_string(),
        kind: "function".to_string(),
        file: file.to_string(),
        start_line,
        end_line,
        start_byte,
        end_byte,
        hash: H.to_string(),
    }
}

#[test]
fn parse_symbol_rows() {
    let found = SymbolAnswer::Found(FoundSymbol {
        place: place("src/lib.rs::check", "src/lib.rs", 3, 5, 20, 61),
        source: "fn check() {}".to_string(),
    });
    let rows: [(&str, String, Option<SymbolAnswer>); 15] = [
        (
            "not indexed true",
            format!(r#"{{"id":"api.pyi::check","file":"api.pyi","hash":"{H}","not_indexed":true}}"#),
            Some(SymbolAnswer::NotIndexed { id: "api.pyi::check".into(), file: "api.pyi".into(), hash: H.into() }),
        ),
        (
            "not indexed string",
            r#"{"id":"crates/ting/Cargo.toml::name","file":"crates/ting/Cargo.toml","hash":"5df6dc3f0d23f2e248f003c5d8724b1f438151dababe5cf8bd6f4d2815228860","not_indexed":"Ting does not index this file: it is ignored, excluded, or not in a language Ting parses.","indexState":[{"root":"."}]}"#.to_string(),
            Some(SymbolAnswer::NotIndexed {
                id: "crates/ting/Cargo.toml::name".into(),
                file: "crates/ting/Cargo.toml".into(),
                hash: "5df6dc3f0d23f2e248f003c5d8724b1f438151dababe5cf8bd6f4d2815228860".into(),
            }),
        ),
        (
            "not indexed false",
            format!(r#"{{"id":"src/lib.rs::check","name":"check","kind":"function","file":"src/lib.rs","start_line":3,"end_line":5,"start_byte":20,"end_byte":61,"hash":"{H}","source":"fn check() {{}}","not_indexed":false}}"#),
            Some(found.clone()),
        ),
        (
            "not indexed without hash",
            r#"{"id":"api.pyi::check","file":"api.pyi","not_indexed":true}"#.to_string(),
            None,
        ),
        (
            "not indexed without id",
            format!(r#"{{"file":"api.pyi","hash":"{H}","not_indexed":true}}"#),
            None,
        ),
        (
            "not indexed without file",
            format!(r#"{{"id":"api.pyi::check","hash":"{H}","not_indexed":true}}"#),
            None,
        ),
        (
            "found",
            format!(r#"{{"id":"src/lib.rs::check","name":"check","kind":"function","file":"src/lib.rs","start_line":3,"end_line":5,"start_byte":20,"end_byte":61,"hash":"{H}","source":"fn check() {{}}","indexState":[{{"root":"."}}]}}"#),
            Some(found.clone()),
        ),
        (
            "unknown keys ignored",
            format!(r#"{{"staleFiles":["src/other.rs"],"extra":{{"x":1}},"id":"src/lib.rs::check","name":"check","kind":"function","file":"src/lib.rs","start_line":3,"end_line":5,"start_byte":20,"end_byte":61,"hash":"{H}","source":"fn check() {{}}"}}"#),
            Some(found),
        ),
        (
            "ambiguous",
            format!(r#"{{"candidates":[{{"id":"src/a.rs::check","name":"check","kind":"function","file":"src/a.rs","start_line":1,"end_line":2,"start_byte":0,"end_byte":15,"hash":"{H}"}},{{"id":"src/b.rs::check","name":"check","kind":"function","file":"src/b.rs","start_line":7,"end_line":9,"start_byte":40,"end_byte":80,"hash":"{H}"}}],"indexState":[]}}"#),
            Some(SymbolAnswer::Ambiguous(vec![
                place("src/a.rs::check", "src/a.rs", 1, 2, 0, 15),
                place("src/b.rs::check", "src/b.rs", 7, 9, 40, 80),
            ])),
        ),
        (
            "not found",
            r#"{"candidates":[],"not_found":"no symbol named nope"}"#.to_string(),
            Some(SymbolAnswer::NotFound { message: "no symbol named nope".to_string() }),
        ),
        ("stale", format!(r#"{{"stale":true,"hash":"{H}"}}"#), Some(SymbolAnswer::Stale { hash: H.to_string() })),
        (
            "stale with extra keys and no lines",
            format!(r#"{{"stale":true,"hash":"{H}","id":"src/lib.rs::check","name":"check","file":"src/lib.rs","candidates":[{{"id":"x"}}],"indexState":[]}}"#),
            Some(SymbolAnswer::Stale { hash: H.to_string() }),
        ),
        ("stale without hash", r#"{"stale":true}"#.to_string(), None),
        (
            "found missing source",
            format!(r#"{{"id":"src/lib.rs::check","name":"check","kind":"function","file":"src/lib.rs","start_line":3,"end_line":5,"start_byte":20,"end_byte":61,"hash":"{H}"}}"#),
            None,
        ),
        ("malformed", r#"{"candidates":["#.to_string(), None),
    ];
    for (name, text, expected) in rows {
        match (parse_symbol(&text), expected) {
            (Ok(answer), Some(expected)) => assert_eq!(answer, expected, "row {name}"),
            (Err(TingError::Unreadable { .. }), None) => {}
            (other, expected) => panic!("row {name}: got {other:?}, expected {expected:?}"),
        }
    }
}
