// codechi:test zut
use crate::after_swift_attributes::after_swift_attributes;

#[test]
fn after_swift_attributes_rows() {
    for (input, expected) in [
        ("@objc public func f", "public func f"),
        ("@available(iOS 15, *) @MainActor", ""),
        ("@a(\")\") x", "x"),
        ("@available(iOS 15,", "@available(iOS 15,"),
        ("func f", "func f"),
        ("@ x", "@ x"),
    ] {
        assert_eq!(after_swift_attributes(input), expected, "{input}");
    }
}
