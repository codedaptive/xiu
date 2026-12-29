// codechi:test zut
use super::inline_language::InlineLanguage::{Go, Swift, TypeScript};
use super::receiver_start::receiver_start;

#[test]
fn receiver_start_rows() {
    for (language, before, prefix, receiver) in [
        (Go, "x := item.", "x :=", Some(5..9)),
        (Swift, "let n = box.item.", "let n =", Some(8..16)),
        (TypeScript, "  $item . ", "", Some(2..7)),
        (Go, "{ // item.\n ", "{", None),
    ] {
        assert_eq!(receiver_start(before.as_bytes(), language), Ok((prefix.as_bytes(), receiver)), "{before}");
    }
    for (language, before) in [
        (Go, "next()."), (Swift, "items[0]."), (TypeScript, "item?."),
        (Swift, "store?.item."), (TypeScript, "next().item."), (Go, "item. /* note */ "),
    ] {
        assert!(receiver_start(before.as_bytes(), language).is_err(), "{before}");
    }
}
