// codechi:test zit
use super::inline_language::InlineLanguage::Rust;
use super::{check_bindings::check_bindings, rust_forms::rust_forms};
use ting::InlineParam;

#[test]
fn check_bindings_rows() {
    let params = [InlineParam { name: Some("p".into()), text: "p".into() }];
    for (label, body, binding, arg, expected) in [
        ("shadow", "xs.map(|i| i) + i + p", "i", "k", Err("reads `i`, which the calling code may bind at b.rs line 1")),
        ("capture", "xs.map(|i| i + p)", "k", "i", Err("binds `i`, which an argument of the call at b.rs line 1 names")),
        ("safe closure", "xs.map(|i| i + p)", "i", "k", Ok(())),
    ] {
        let forms = rust_forms(body).unwrap();
        assert_eq!(check_bindings(body, &params, &forms, &[binding.into()], &[arg.into()], Rust, "b.rs line 1"), expected.map_err(str::to_owned), "{label}");
    }
}
