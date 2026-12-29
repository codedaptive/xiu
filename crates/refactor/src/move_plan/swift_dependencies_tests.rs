use super::{swift_dependencies, swift_tokens};

#[test]
fn swift_dependencies_preserve_same_line_occurrences() {
    let code = "b . secret + b . secret";
    let tokens: Vec<_> = code.split_ascii_whitespace().map(|s| (s, 1)).collect();
    let uses = swift_dependencies(&tokens);
    assert_eq!(uses, [("b", None), ("secret", Some("b")), ("b", None), ("secret", Some("b"))]);
    assert!(std::ptr::eq(uses[1].0, &code[4..10]));
    assert!(std::ptr::eq(uses[3].0, &code[17..23]));
}

#[test]
fn swift_dependencies_respect_the_binding_scope() {
    for (code, free, member) in [
        ("func f ( ) { helper ( ) }", true, false),
        ("func f ( ) { other . helper ( ) }", false, true),
        ("func f ( ) { call ( helper : 1 ) }", false, false),
        ("func f ( _ helper : Int ) { print ( helper ) }", false, false),
        ("func f ( helper x : Int ) { return x }", false, false),
        ("func f ( helper x : Int ) { return helper }", true, false),
        ("func f ( helper : Int = helper ( ) ) { return helper }", true, false),
        ("func f ( ) { let helper = 1 ; return helper }", false, false),
        ("func f ( ) { var helper = helper ( ) ; return helper }", true, false),
        ("func f ( ) { func helper ( ) { } ; helper ( ) }", false, false),
        ("func f ( ) { do { let helper = 1 ; print ( helper ) } ; helper ( ) }", true, false),
        ("func f ( ) { if let helper = value { print ( helper ) } }", false, false),
        ("func f ( ) { for helper in values { print ( helper ) } }", false, false),
        ("func f ( ) { guard let helper else { return } }", true, false),
        ("func f ( ) { values . map { ( helper : Int ) in helper } }", false, false),
        ("func f ( ) { values . map { helper in helper + 1 } }", false, false),
        ("func f ( ) { values . map { helper in helper } ; return helper }", true, false),
        ("func f ( ) { let helper = 1 ; return other . helper }", false, true),
        ("func f() { print(1...helper) }", true, false),
        ("func f() { print(1..<helper) }", true, false),
        ("func f() { print(1...other.helper) }", false, true),
        ("func f() { let helper = 4; print(1...helper) }", false, false),
        ("func f() { let helper = 4; print(1..<helper) }", false, false),
        ("func f() { do { let helper = 4; print(helper) }; print(1...helper) }", true, false),
    ] {
        let tokens = swift_tokens(code);
        let uses = swift_dependencies(&tokens);
        assert_eq!(uses.contains(&("helper", None)), free, "{code}");
        assert_eq!(uses.contains(&("helper", Some("other"))), member, "{code}");
        assert!(!uses.contains(&("helper", Some("."))), "{code}");
    }
}
