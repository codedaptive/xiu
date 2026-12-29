// codechi:test zut
use super::inline_language::InlineLanguage::{Swift, TypeScript};
use super::place_dependent_name::place_dependent_name;

#[test]
fn place_dependent_name_guard_rows() {
    for (language, body, expected) in [
        (Swift, r##"#"\#(await fetch())"#"##, Some("await")),
        (Swift, r##"#"await fetch()"#"##, None),
        (Swift, r###"##"\#(await fetch())"##"###, None),
        (Swift, r##"#"\#(value.await) \#("\(await fetch())")"#"##, Some("await")),
        (Swift, r#""\(`await`) \(call(await: 1)) \(value.await)""#, None),
        (Swift, r#""\(show("await fetch()")) \(awaited)""#, None),
        (TypeScript, "`before ${value.await} ${`nested ${await fetch()}`}`", Some("await")),
        (TypeScript, "`${await fetch()} ${value.await}`", Some("await")),
        (TypeScript, "`await ${value./* gap */await} ${{await: awaited}}`", None),
        (TypeScript, "`${`await fetch()`} ${'await'} ${/* await */ value}`", None),
        (TypeScript, r"`\${await fetch()} ${item.await}`", None),
        (TypeScript, "/await/", None),
        (TypeScript, "({ await() { return 1; } })", None),
    ] {
        assert_eq!(place_dependent_name(body, &[], &[], language).as_deref(), expected, "{body}");
    }
}
