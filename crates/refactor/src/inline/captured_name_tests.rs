// codechi:test zut
use super::captured_name::captured_name;

#[test]
fn captured_name_rows() {
    let arg = |id: &str| Ok(vec![id.to_owned()]);
    for (row, local, args, expected) in [
        (2, vec!["i".into()], vec![arg("list"), arg("i")], Ok(Some("i".into()))),
        (3, vec!["i".into()], vec![arg("list"), arg("k")], Ok(None)),
        (4, vec!["i".into()], vec![arg("list"), arg("obj")], Ok(None)),
        (5, vec![], vec![arg("i")], Ok(None)),
    ] {
        assert_eq!(captured_name(&local, args), expected, "row {row}");
    }
}
