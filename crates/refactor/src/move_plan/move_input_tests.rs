// codechi:test zit
use crate::MoveInput;
use std::collections::{BTreeMap, BTreeSet};
use ting::{Completeness, FileModulePath, ReferencesAnswer, SymbolPlace};

pub(super) fn source() -> SymbolPlace {
    SymbolPlace {
        id: "a.rs::f".into(), file: "a.rs".into(), name: "f".into(), kind: "function".into(),
        start_line: 2, end_line: 2, start_byte: 10, end_byte: 23, hash: "old".into(),
    }
}

pub(super) fn placed(symbol: &mut SymbolPlace, text: &str) {
    let mut offset = 0;
    for (index, raw) in text.split_inclusive('\n').enumerate() {
        let line = u32::try_from(index + 1).unwrap();
        if line == symbol.start_line {
            symbol.start_byte = u64::try_from(offset + raw.len() - raw.trim_start().len()).unwrap();
        }
        if line == symbol.end_line {
            symbol.end_byte = u64::try_from(offset + raw.trim_end_matches(['\r', '\n']).len()).unwrap();
        }
        offset += raw.len();
    }
}

pub(super) fn refs() -> ReferencesAnswer {
    ReferencesAnswer {
        id: "a.rs::f".into(), files: vec![], places: vec![],
        completeness: Completeness { complete: true, reasons: vec![] },
    }
}

pub(super) fn input(source: &SymbolPlace) -> MoveInput<'_> {
    let modules = [("a.rs", "crate::a", Some("old")), ("b.rs", "crate::b", None)]
        .into_iter().map(|(file, module, hash)| (file.into(), FileModulePath {
            file: file.into(), hash: hash.map(String::from), language: "rust".into(),
            module_path: Some(module.into()), crate_name: Some("lib".into()),
            parent: Some("lib.rs".into()), ..Default::default()
        })).collect();
    MoveInput {
        source, target: "b.rs", language: "rust", importers: BTreeSet::new(), modules,
        imports: BTreeMap::from([("a.rs".into(), vec![]), ("b.rs".into(), vec![])]),
        symbols: BTreeMap::from([("a.rs".into(), vec![])]),
        contents: BTreeMap::new(), separators: BTreeMap::new(),
        folder_has_init: false, siblings_have_init: false, init_path: String::new(),
    }
}
