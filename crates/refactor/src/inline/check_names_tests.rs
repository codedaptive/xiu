// codechi:test zit
use super::check_names::check_names;
use super::language::Language;
use super::InlineParam;

#[test]
fn check_names_rows() {
    let params = [InlineParam { name: Some("a".into()), text: "a".into() }];
    for (body, expected) in [
        ("a + STEP", Err("names `STEP`, which may not be in scope at b.rs line 1".into())),
        ("vec![a]", Ok(())),
    ] {
        assert_eq!(check_names(body, &params, Language::Rust, "b.rs line 1"), expected, "{body}");
    }
}
