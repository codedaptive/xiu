// codechi:test zit
use super::move_input_tests::{placed, refs};
use crate::{plan_move, MoveInput, MoveOutcome, MoveRefusal, MoveWrite};
use std::collections::{BTreeMap, BTreeSet};
use ting::{FileModulePath, ImportLine, SymbolPlace};

#[test]
fn plan_move_python_rows() {
    let rows = [
        (
            "new target inherits source crlf",
            "def g():\r\n    pass\r\n@cache\r\ndef f():\r\n    pass\r\n", "\r\n",
            "f", 4, 5, None, Some("\r\n"), None,
            Ok(vec![
                MoveWrite { path: "a.py".into(), text: "def g():\r\n    pass\r\n".into() },
                MoveWrite { path: "b.py".into(), text: "@cache\r\ndef f():\r\n    pass\r\n".into() },
                MoveWrite { path: "c.py".into(), text: "from pkg.b import f\r\nf()\r\n".into() },
            ]),
        ),
        (
            "existing crlf target keeps crlf",
            "def g():\n    pass\n@cache\ndef f():\n    pass\n", "\n",
            "f", 4, 5, Some(("def h():\r\n    pass", "\r\n")), Some("\r\n"), None,
            Ok(vec![
                MoveWrite { path: "a.py".into(), text: "def g():\n    pass\n".into() },
                MoveWrite { path: "b.py".into(), text: "def h():\r\n    pass\r\n\r\n@cache\r\ndef f():\r\n    pass\r\n".into() },
                MoveWrite { path: "c.py".into(), text: "from pkg.b import f\r\nf()\r\n".into() },
            ]),
        ),
        (
            "parted decorator run", "@cache\n\ndef f():\n    pass\n", "\n",
            "f", 3, 4, None, None, None,
            Err(MoveRefusal { outcome: MoveOutcome::Refused, kind: None,
                policy: None, reason: "a.py:1: an attribute, decorator or doc line parted from the symbol".into() }),
        ),
        (
            "leading code shares symbol line", "def g():\n    pass\nx = 1; def f():\n    pass\n", "\n",
            "f", 3, 4, None, None, Some(25),
            Err(MoveRefusal { outcome: MoveOutcome::Refused, kind: None,
                policy: None, reason: "a.py:3: other code shares the symbol's line".into() }),
        ),
    ];
    for (name, source_text, source_eol, symbol_name, start, end, target, importer_eol, start_byte, expected) in rows {
        let mut source = SymbolPlace {
            id: "a.py::f".into(), name: symbol_name.into(), kind: "function".into(), file: "a.py".into(),
            start_line: start, end_line: end, start_byte: 0, end_byte: 0, hash: "old".into(),
        };
        placed(&mut source, source_text);
        if let Some(start_byte) = start_byte {
            source.start_byte = start_byte;
        }
        let modules = [("a.py", "pkg.a", Some("old")),
            ("b.py", "pkg.b", target.map(|_| "existing")), ("c.py", "pkg.c", Some("old"))]
            .into_iter().map(|(file, module, hash)| (file.into(), FileModulePath {
                file: file.into(), hash: hash.map(String::from), language: "python".into(),
                module_path: Some(module.into()), ..Default::default()
            })).collect();
        let mut facts = MoveInput {
            source: &source, target: "b.py", language: "python", importers: BTreeSet::new(), modules,
            imports: BTreeMap::from([("a.py".into(), vec![]), ("b.py".into(), vec![])]),
            symbols: BTreeMap::from([("a.py".into(), vec![])]),
            contents: BTreeMap::from([("a.py".into(), source_text.into())]),
            separators: BTreeMap::from([("a.py".into(), source_eol.into())]),
            folder_has_init: false, siblings_have_init: false, init_path: String::new(),
        };
        if let Some((text, eol)) = target {
            facts.contents.insert("b.py".into(), text.into());
            facts.separators.insert("b.py".into(), eol.into());
        }
        if let Some(eol) = importer_eol {
            facts.importers.insert("c.py".into());
            facts.contents.insert("c.py".into(), format!("from pkg.a import f{eol}f(){eol}"));
            facts.separators.insert("c.py".into(), eol.into());
            facts.imports.insert("c.py".into(), vec![ImportLine {
                line: 1, text: "from pkg.a import f".into(), names: vec!["f".into()], from: Some("pkg.a".into()),
            }]);
        }
        assert_eq!(plan_move(&facts, &refs()), expected, "{name}");
    }
}
