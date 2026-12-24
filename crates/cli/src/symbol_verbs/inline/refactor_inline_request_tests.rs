// codechi:test zut
use super::refactor_inline_request;
use crate::answer::Outcome;
use refactor::DefinitionLines;
use ting::{InlineVerdict, SymbolPlace};

#[test]
fn inline_source_and_deletion_follow_symbol_lines() {
    for (file, language, text, start_line, end_line, start_byte, end_byte, delete, expected) in [
        ("a.py", "python", "@cache\ndef dbl(a):\n    return a * 2\nnext()\n", 2, 3, 7, 35, true,
            Ok(("@cache\ndef dbl(a):\n    return a * 2\n", Some(DefinitionLines { start_line: 1, end_line: 3 })))),
        ("a.rs", "rust", "/// doc\r\nfn dbl(a: i32) -> i32 { a * 2 }\r\n", 2, 2, 9, 40, false,
            Ok(("/// doc\r\nfn dbl(a: i32) -> i32 { a * 2 }\r\n", None))),
        ("b.py", "python", "x = 1\ndef dbl(a):\n    return a * 2", 2, 3, 6, 34, true,
            Ok(("def dbl(a):\n    return a * 2", Some(DefinitionLines { start_line: 2, end_line: 3 })))),
        ("b.rs", "rust", "#[inline]\n\nfn dbl(a: i32) -> i32 { a * 2 }\n", 3, 3, 11, 42, false,
            Err("b.rs:1: an attribute, decorator or doc line parted from the symbol")),
    ] {
        let result = refactor_inline_request(
            SymbolPlace {
                id: "id".into(), name: "dbl".into(), kind: "function".into(), file: file.into(),
                start_line, end_line, start_byte, end_byte, hash: "hash".into(),
            },
            language,
            InlineVerdict::Inlinable { body: "a * 2".into(), params: vec![] },
            vec![], text.as_bytes(), delete,
        );
        match expected {
            Ok((source, lines)) => {
                let request = result.unwrap();
                assert_eq!(request.definition_source, source, "{file}");
                assert_eq!(request.delete, lines, "{file}");
            }
            Err(reason) => {
                let answer = result.unwrap_err();
                assert_eq!(answer.outcome, Outcome::Refused, "{file}");
                assert_eq!(answer.reason.as_deref(), Some(reason), "{file}");
            }
        }
    }
}
