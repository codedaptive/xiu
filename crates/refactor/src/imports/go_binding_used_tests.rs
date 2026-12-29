use super::go_binding_used::go_binding_used;
use super::ImportRefusal;
use ting::{PlaceKind, ReferencePlace};

#[test]
fn go_binding_used_rows() {
    for (source, binding, expected) in [
        ("helpers.F(); helpers.F().Other()", "helpers", false),
        ("helpers.F(); helpers.Other()", "helpers", true),
        ("var v h.F2", "h", true),
        ("func f(xs ...h.Type) {}", "h", true),
        ("h /* package */ . // selector\n Other", "h", true),
        ("h /* package */ . /* selector */ F()", "h", false),
        ("var x 工具.値", "工具", true),
        ("other.F(); F(); helpers()", "helpers", false),
        ("myhelpers.Other(); helpers2.Other(); αhelpers.Other()", "helpers", false),
        ("obj. /* field */ helpers.Other()", "helpers", false),
        ("// h.Other()\n/* h.Other\n h.More */ h.F()", "h", false),
        (r#"import h "h.Other/path""#, "h", false),
        (r#"s := "\"h.Other()""#, "h", false),
        ("s := `text\nh.Other()\n`; h.F()", "h", false),
        ("s := `h.F()`; r := '\"'; h.Other()", "h", true),
    ] {
        let lines: Vec<_> = source.lines().collect();
        assert_eq!(go_binding_used(&lines, binding, "F", &[]), Ok(expected), "{source}");
    }

    for (source, places, expected) in [
        ("h.F()", &[(1, 2, 3)][..], Ok(false)),
        ("h.F(); h.Other()", &[(1, 2, 3)], Ok(true)),
        ("package p\nh /* c */ .\n F()", &[(3, 1, 2)], Ok(false)),
        (r#"s := "é𝄞"; h.F()"#, &[(1, 14, 15)], Ok(false)),
        ("F()", &[(1, 0, 1)], Err(true)),
        ("h.F(); F()", &[(1, 2, 3), (1, 7, 8)], Err(true)),
        ("x.F()", &[(1, 2, 3)], Err(true)),
        ("x.h.F()", &[(1, 4, 5)], Err(true)),
        ("h.G()", &[(1, 2, 3)], Err(true)),
        ("h.Foo()", &[(1, 2, 3)], Err(true)),
        ("// h.F()", &[(1, 5, 6)], Err(true)),
        (r#"s := "h.F""#, &[(1, 8, 9)], Err(true)),
        ("/* open\nh.F()", &[(2, 2, 3)], Err(true)),
        ("h.F()", &[(0, 2, 3)], Err(true)),
        ("h.F()", &[(2, 2, 3)], Err(true)),
        ("h.F()", &[(1, 3, 2)], Err(true)),
        ("h.F()", &[(1, 9, 10)], Err(true)),
    ] {
        let lines: Vec<_> = source.lines().collect();
        let uses: Vec<_> = places.iter().map(|&(line, col, end_col)| ReferencePlace {
            file: "f.go".into(), line, col, end_col, kind: PlaceKind::Use, verified: true,
        }).collect();
        let actual = go_binding_used(&lines, "h", "F", &uses.iter().collect::<Vec<_>>())
            .map_err(|error| matches!(error, ImportRefusal::UnsafeMove { form } if form.contains("bare")));
        assert_eq!(actual, expected, "{source} {places:?}");
    }
}
