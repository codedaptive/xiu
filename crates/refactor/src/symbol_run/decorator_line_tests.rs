// codechi:test zut
use super::decorator_line;

#[test]
fn decorator_line_rows() {
    for (code, want) in [
        ("@$dec", true),
        ("@$dec.$x()", true),
        ("@a", true),
        ("@a.b()", true),
        ("@a.b() @c", true),
        ("@a('x)')", true),
        ("@a({ b: [1] })", true),
        ("@", false),
        ("@a(", false),
        ("@a class G {}", false),
        ("@a()x", false),
        ("x", false),
        ("@.a", false),
    ] {
        assert_eq!(decorator_line(code), want, "{code:?}");
    }
}
