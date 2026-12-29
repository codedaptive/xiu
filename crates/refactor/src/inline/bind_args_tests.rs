// codechi:test zit
use super::inline_language::InlineLanguage::{Python, Rust, Swift};
use super::bind_args::bind_args;
use ting::InlineParam;

#[test]
fn bind_args_rows() {
    let x = (Some("x"), "x");
    let y = (Some("y"), "y");
    let star = (Some("rest"), "*rest");
    for (text, arg) in [("x: Int", "1"), ("by x: Int", "x: 1"), ("_ x: Int", "x: 1")] {
        let params = [InlineParam { name: Some("x".into()), text: text.into() }];
        assert!(bind_args(&[arg], &params, Swift).is_err(), "{text} with {arg}");
    }
    for (label, language, params, args, expected) in [
        (
            "swift receiver and labels", Swift,
            vec![(Some("self"), ""), (Some("x"), "_ x: String"), (Some("y"), "by y: Int")],
            vec!["counter", "\"a:b\"", "by: 2"], Ok(vec!["counter", "\"a:b\"", "2"]),
        ),
        ("swift default label", Swift, vec![(Some("x"), "x: Int")], vec!["x: 1"], Ok(vec!["1"])),
        ("rust positional", Rust, vec![x, y], vec![" y=1 ", "*p"], Ok(vec!["y=1", "*p"])),
        ("python positional", Python, vec![x, y], vec![" a == b ", "2"], Ok(vec!["a == b", "2"])),
        ("reordered", Python, vec![x, y], vec!["y = 2 ", "x= 1"], Ok(vec!["1", "2"])),
        ("mixed", Python, vec![x, y], vec!["a", "y=f(z=3)"], Ok(vec!["a", "f(z=3)"])),
        (
            "unnamed before collector", Python, vec![star, (None, "(a,b)")], vec![],
            Err("parameter `(a,b)` has no single name"),
        ),
        (
            "collector before star", Python, vec![star], vec!["*items"],
            Err("parameter `*rest` collects extra arguments"),
        ),
        ("star before keyword", Python, vec![x], vec!["z=1", "**kw"], Err("a star argument")),
        ("unknown", Python, vec![x], vec!["z=1"], Err("unknown keyword `z`")),
        ("duplicate", Python, vec![x], vec!["x=1", "x=2"], Err("`x` given twice")),
        ("already positional", Python, vec![x, y], vec!["1", "x=2"], Err("`x` given twice")),
        (
            "positional last", Python, vec![x, y], vec!["y=1", "2"],
            Err("a positional argument after a keyword"),
        ),
        ("extra", Rust, vec![x], vec!["1", "2"], Err("2 arguments for 1 parameters")),
        (
            "omitted default", Python, vec![x, (Some("y"), "y=4")], vec!["1"],
            Err("1 arguments for 2 parameters"),
        ),
    ] {
        let params: Vec<_> = params.into_iter().map(|(name, text)| InlineParam {
            name: name.map(str::to_owned),
            text: text.into(),
        }).collect();
        assert_eq!(
            bind_args(&args, &params, language),
            expected.map(|values| values.into_iter().map(str::to_owned).collect()).map_err(str::to_owned),
            "{label}"
        );
    }
}
