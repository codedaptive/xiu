use super::body_error::BodyError;
use super::c3_statement::c3_statement;
use super::inline_language::InlineLanguage::{self, Go, Swift, TypeScript};

#[test]
fn c3_statement_rows() {
    let rows: [(InlineLanguage, &[(usize, &str)], Result<bool, BodyError>); 10] = [
        (Go, &[(0, "func"), (0, "add"), (0, "("), (1, "x"), (1, "int"), (1, ")"), (0, "int"), (0, "{"), (1, "return"), (1, "x"), (1, "+"), (1, "1"), (1, "}")], Ok(false)),
        (Go, &[(0, "func"), (0, "show"), (0, "("), (1, "x"), (1, "int"), (1, ")"), (0, "{"), (1, "touch"), (1, "("), (2, "x"), (2, ")"), (1, "}")], Ok(true)),
        (Go, &[(0, "func"), (0, "show"), (0, "("), (1, "x"), (1, "int"), (1, ")"), (0, "{"), (1, "}")], Err(BodyError::Unreadable("an empty body".into()))),
        (Swift, &[(0, "func"), (0, "add"), (0, "("), (1, "_"), (1, "x"), (1, ":"), (1, "Int"), (1, ")"), (0, "-"), (0, ">"), (0, "Int"), (0, "{"), (1, "x"), (1, "+"), (1, "1"), (1, "}")], Ok(false)),
        (Swift, &[(0, "func"), (0, "show"), (0, "("), (1, "_"), (1, "x"), (1, ":"), (1, "Int"), (1, ")"), (0, "{"), (1, "touch"), (1, "("), (2, "x"), (2, ")"), (1, "}")], Ok(true)),
        (Swift, &[(0, "func"), (0, "show"), (0, "("), (1, "_"), (1, "x"), (1, ":"), (1, "Int"), (1, ")"), (0, "-"), (0, ">"), (0, "Void"), (0, "{"), (1, "touch"), (1, "("), (2, "x"), (2, ")"), (1, "}")], Ok(true)),
        (Swift, &[(0, "func"), (0, "show"), (0, "("), (1, "_"), (1, "x"), (1, ":"), (1, "Int"), (1, ")"), (0, "-"), (0, ">"), (0, "("), (1, ")"), (0, "{"), (1, "touch"), (1, "("), (2, "x"), (2, ")"), (1, "}")], Ok(true)),
        (TypeScript, &[(0, "function"), (0, "add"), (0, "("), (1, "x"), (1, ":"), (1, "number"), (1, ")"), (0, ":"), (0, "number"), (0, "{"), (1, "return"), (1, "x"), (1, "+"), (1, "1"), (1, ";"), (1, "}")], Ok(false)),
        (TypeScript, &[(0, "show"), (0, "("), (1, "x"), (1, ":"), (1, "number"), (1, ")"), (0, ":"), (0, "void"), (0, "{"), (1, "this"), (1, "."), (1, "log"), (1, "("), (2, "x"), (2, ")"), (1, ";"), (1, "}")], Ok(true)),
        (TypeScript, &[(0, "const"), (0, "f"), (0, "="), (0, "("), (1, "x"), (1, ":"), (1, "number"), (1, ")"), (0, "="), (0, ">"), (0, "x")], Err(BodyError::Unreadable("a definition whose body cannot be read".into()))),
    ];
    for (language, tokens, expected) in rows {
        assert_eq!(c3_statement(tokens, language), expected, "{language:?} {tokens:?}");
    }
}
