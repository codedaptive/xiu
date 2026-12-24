// codechi:test zit
use super::plan_inline_tests::{python_request, request, rewritten};
use super::{plan_inline, InlineRefusal, InlineRefusalKind, InlineRequest, InlineRewrite};

#[test]
fn plan_inline_parity_rows() {
    let rows = [
        ("typescript language", InlineRequest {
            language: "typescript".into(),
            ..request("add", "a + b", &["a: i32", "b: i32"], "let x = add(1, y);")
        }, Err(InlineRefusal {
            kind: InlineRefusalKind::UnsupportedLanguage, path: None, line: None,
            reason: "not supported for typescript yet".into(),
        })),
        ("Python CRLF", python_request("dbl", "f(x,\n 2)",
            "def dbl(x): return f(x,\n 2)", "x = dbl(y)\r\n"),
            Ok(vec![InlineRewrite {
                path: "b.py".into(), ..rewritten("x = f(y,\r\n 2)\r\n", &[1])
            }])),
    ];
    for (label, input, expected) in rows {
        assert_eq!(plan_inline(&input), expected, "{label}");
    }
}
