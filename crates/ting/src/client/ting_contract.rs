use crate::{
    ImportsAnswer, InlineCheckLookup, InlineVerdict, Lookup, ModulePathAnswer, ParseCheckAnswer,
    Part, SymbolAnswer, SymbolsInAnswer, Ting,
};
use std::path::Path;

pub fn ting_contract(ting: &dyn Ting, repo: &Path) {
    for part in [Part::A, Part::B, Part::C] {
        assert!(ting.answers(part), "answers: unavailable {part:?}");
    }
    check_symbols(ting, repo);
    check_parse(ting, repo);
    check_callers(ting, repo);
    check_module(ting, repo);
    let changed = ting.changed(repo, &["src/lib.rs"]);
    assert!(matches!(&changed, Ok(answer) if answer.accepted.iter().any(|p| p == "src/lib.rs")),
        "changed: {changed:?}");
}

fn check_symbols(ting: &dyn Ting, repo: &Path) {
    let symbol = ting.symbol(repo, "plus_one");
    let Ok(SymbolAnswer::Found(found)) = symbol else { panic!("symbol plus_one: {symbol:?}") };
    assert_eq!(found.place.name, "plus_one", "symbol name");
    assert_eq!(found.place.kind, "function", "symbol kind");
    assert_eq!(found.place.file, "src/lib.rs", "symbol file");
    let duplicate = ting.symbol(repo, "duplicate");
    assert!(matches!(&duplicate, Ok(SymbolAnswer::Ambiguous(items)) if items.len() == 2),
        "symbol duplicate: {duplicate:?}");
    assert!(matches!(ting.symbol(repo, "nope_nothing"), Ok(SymbolAnswer::NotFound { .. })),
        "symbol: expected NotFound");
    let file = ting.symbols_in(repo, "src/lib.rs");
    let Ok(SymbolsInAnswer::Found(found)) = file else { panic!("symbols_in: {file:?}") };
    for name in ["plus_one", "caller", "duplicate"] {
        assert!(found.symbols.iter().any(|s| s.name == name), "symbols_in: missing {name}");
    }
    assert!(matches!(ting.symbols_in(repo, "src/missing.rs"), Ok(SymbolsInAnswer::NotFound { .. })),
        "symbols_in: expected NotFound");
}

fn check_parse(ting: &dyn Ting, repo: &Path) {
    assert!(matches!(ting.parse_check(repo, "src/lib.rs", b"fn ok() {}"), Ok(ParseCheckAnswer::Parses)),
        "parse_check: expected Parses");
    let broken = ting.parse_check(repo, "src/lib.rs", b"fn broken( {");
    let Ok(ParseCheckAnswer::Errors(errors)) = broken else { panic!("parse_check: {broken:?}") };
    assert!(!errors.is_empty(), "parse_check: no errors");
    assert!(errors.iter().all(|e| e.line >= 1), "parse_check: invalid line");
}

fn check_callers(ting: &dyn Ting, repo: &Path) {
    let refs = ting.references(repo, "src/lib.rs::plus_one");
    assert!(matches!(&refs, Ok(Lookup::Answered(a)) if a.places.iter().any(|p| p.file == "src/lib.rs")),
        "references: {refs:?}");
    assert!(matches!(ting.references(repo, "nope_nothing"), Ok(Lookup::NotFound { .. })),
        "references: expected NotFound");
    let reach = ting.reachable(repo, "src/lib.rs::plus_one");
    let Ok(Lookup::Answered(answer)) = reach else { panic!("reachable: {reach:?}") };
    assert!(answer.reached, "reachable: plus_one not reached");
    assert!(answer.by.iter().any(|p| p.id.as_deref() == Some("src/lib.rs::caller")),
        "reachable: missing caller");
    let orphaned = ting.orphaned_by(repo, &["src/lib.rs::caller"]);
    assert!(matches!(&orphaned, Ok(Lookup::Answered(a)) if a.ids == ["src/lib.rs::caller"]),
        "orphaned_by: {orphaned:?}");
    let missing = ting.orphaned_by(repo, &["nope_nothing"]);
    assert!(matches!(missing, Ok(Lookup::NotFound { .. })), "orphaned_by: {missing:?}");
}

fn check_module(ting: &dyn Ting, repo: &Path) {
    let path = ting.module_path(repo, "src/other.rs", "rust");
    assert!(matches!(&path, Ok(ModulePathAnswer::Found(p)) if p.module_path.as_deref() == Some("crate::other")),
        "module_path: {path:?}");
    let imports = ting.imports(repo, "src/lib.rs");
    assert!(matches!(&imports, Ok(ImportsAnswer::Found(f))
        if f.imports.iter().any(|i| i.text == "use std::cmp::max;")), "imports: {imports:?}");
    let inline = ting.inline_check(repo, "src/lib.rs::plus_one");
    assert!(matches!(&inline, Ok(InlineCheckLookup::Checked(Lookup::Answered(a)))
        if matches!(a.verdict, InlineVerdict::Inlinable { .. })), "inline_check: {inline:?}");
}
