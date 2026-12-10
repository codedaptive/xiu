use crate::completeness::Completeness;
use crate::file_hash::FileHash;
use crate::lookup::Lookup;
use crate::orphan::Orphan;
use crate::orphaned_by_answer::OrphanedByAnswer;
use crate::parse_lookup::parse_lookup;

const H: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn orphan(name: &str, start_line: u32, end_line: u32) -> Orphan {
    Orphan {
        id: format!("src/lib.rs::{name}"),
        name: name.to_string(),
        kind: "function".to_string(),
        file: "src/lib.rs".to_string(),
        start_line,
        end_line,
    }
}

fn answer(orphaned: Vec<Orphan>, stale: bool) -> OrphanedByAnswer {
    OrphanedByAnswer {
        ids: vec!["src/lib.rs::caller".to_string()],
        orphaned,
        files: vec![FileHash { file: "src/lib.rs".to_string(), hash: Some(H.to_string()), stale }],
        completeness: Completeness { complete: true, reasons: vec![] },
    }
}

/// An answer text for the id `src/lib.rs::caller` with the given `orphaned` list and file staleness.
fn text(orphaned: &str, stale: bool) -> String {
    format!(r#"{{"ids":["src/lib.rs::caller"],"orphaned":[{orphaned}],"files":[{{"file":"src/lib.rs","hash":"{H}","stale":{stale}}}],"completeness":{{"complete":true,"reasons":[]}},"staleFiles":[]}}"#)
}

#[test]
fn orphaned_by_answer_rows() {
    let leaf = r#"{"id":"src/lib.rs::leaf","name":"leaf","kind":"function","file":"src/lib.rs","start_line":2,"end_line":2}"#;
    let deep = r#"{"id":"src/lib.rs::deep","name":"deep","kind":"function","file":"src/lib.rs","start_line":8,"end_line":10}"#;
    let rows: [(&str, String, OrphanedByAnswer); 3] = [
        (
            "two orphans",
            text(&format!("{leaf},{deep}"), false),
            answer(vec![orphan("leaf", 2, 2), orphan("deep", 8, 10)], false),
        ),
        ("none orphaned", text("", false), answer(vec![], false)),
        ("stale file keeps its entry", text(leaf, true), answer(vec![orphan("leaf", 2, 2)], true)),
    ];
    for (name, text, expected) in rows {
        assert_eq!(parse_lookup::<OrphanedByAnswer>(&text), Ok(Lookup::Answered(expected)), "row {name}");
    }
}
