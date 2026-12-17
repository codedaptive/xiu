// codechi:test zut
use crate::language::Language::{Python, Rust};
use super::captured_name::captured_name;

#[test]
fn captured_name_rows() {
    let closure = "items.iter().map(|i| i + n).count()";
    for (language, body, args, expected) in [
        (Python, "[i * x for i in range(3)]", vec!["i"], Some("i")),
        (Rust, closure, vec!["list", "i"], Some("i")),
        (Rust, closure, vec!["list", "k"], None),
        (Rust, closure, vec!["list", "obj.i"], None),
        (Python, "i + x", vec!["i"], None),
    ] {
        let args: Vec<_> = args.into_iter().map(str::to_owned).collect();
        assert_eq!(captured_name(body, &args, language), Ok(expected.map(str::to_owned)), "{body} {args:?}");
    }
}
