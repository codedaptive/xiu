// codechi:test zut
use super::link_hash;
use std::path::Path;

#[test]
fn link_hash_cases() {
    for (text, expected) in [
        ("abc", "4266fd0c3e8e47f181d1f8e1abe04070a114d810b9b428bd5748da7838f9b062"),
        ("", "c2cfa8e0d5b5aa206c035ba63332e9a1243b25282e156e07aa01ba0a58099dc3"),
    ] {
        assert_eq!(link_hash(Path::new(text)), expected, "{text:?}");
    }
}
