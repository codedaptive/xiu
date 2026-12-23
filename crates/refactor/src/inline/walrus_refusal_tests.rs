// codechi:test zit
use super::{python_forms::python_forms, walrus_refusal::walrus_refusal};
use ting::InlineParam;

#[test]
fn walrus_refusal_rows() {
    for (label, body, param, content, expected) in [
        ("named outside", "(y := a) + y", "a", "y = 0\nz = f(1)\n", Some("binds `y` with `:=`, which the calling code names outside the call at a.py line 2")),
        ("not named", "(y := a) + y", "a", "z = f(1)\n", None),
        ("whole word", "(y := a) + y", "a", "ty = 0\nz = f(1)\n", None),
        ("parameter", "(y := 1) + y", "y", "z = f(1)\n", Some("binds `y` with `:=`, which is a parameter")),
        ("comprehension walrus", "[(t := i) for i in a]", "a", "t = 1\nz = f(1)\n", Some("binds `t` with `:=`, which the calling code names outside the call at a.py line 2")),
        ("lambda walrus", "(lambda a: (t := a))(b)", "a", "t = 1\nz = f(1)\n", None),
    ] {
        let forms = python_forms(body).unwrap();
        let params = [InlineParam { name: Some(param.into()), text: param.into() }];
        let start = content.find("f(1)").unwrap();
        assert_eq!(walrus_refusal(&forms, &params, content, start..start + 4, "a.py line 2"), expected.map(str::to_owned), "{label}");
    }
}
