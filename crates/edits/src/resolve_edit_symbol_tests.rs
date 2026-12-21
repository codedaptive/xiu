// codechi:test zut
use crate::{resolve_edit_symbol, EditSymbolRefusal, EditSymbolRequest, Outcome};
use std::path::Path;
use ting::{FakeTing, FoundSymbol, SymbolAnswer, SymbolPlace};

#[test]
fn resolves_the_edit_path_or_returns_the_refusal() {
    let request = EditSymbolRequest {
        symbol: "a".into(),
        old_source: "fn a() {}".into(),
        new_source: "fn b() {}".into(),
        base_hash: None,
        dry_run: false,
    };
    let place = SymbolPlace {
        id: "src/a.rs::a".into(),
        name: "a".into(),
        kind: "function".into(),
        file: "src/a.rs".into(),
        start_line: 1,
        end_line: 1,
        start_byte: 0,
        end_byte: 9,
        hash: "abc".into(),
    };
    let rows = [
        ("found", SymbolAnswer::Found(FoundSymbol { place, source: "fn a() {}".into() }), Ok("src/a.rs")),
        ("not found", SymbolAnswer::NotFound { message: "no symbol named a".into() },
         Err((Outcome::Refused, "no symbol named a"))),
    ];
    for (name, answer, want) in rows {
        let ting = FakeTing { symbols: [("a".into(), Ok(answer))].into(), ..Default::default() };
        let result = resolve_edit_symbol(Path::new("/repo"), &request, &ting);
        let got = match &result {
            Ok(edit) => Ok(edit.path()),
            Err(EditSymbolRefusal::Answer { outcome, reason, .. }) => Err((*outcome, reason.as_str())),
            Err(EditSymbolRefusal::Disk(error)) => panic!("{name}: disk error {error:?}"),
        };
        assert_eq!(got, want, "{name}");
        assert!(ting.changed.borrow().is_empty(), "{name}");
    }
}
