// codechi:test zut
use super::link_hash;
use std::path::Path;

#[test]
fn link_hash_cases() {
    #[cfg(unix)]
    use std::os::unix::ffi::OsStrExt;

    for (name, text, expected) in [
        #[cfg(unix)]
        (
            "raw unix",
            Path::new(std::ffi::OsStr::from_bytes(b"../\xff")),
            "044f20bc4f163578ac1cc88441a2cb18f209010542d3bea15b736c214b40dd1f",
        ),
        ("abc", Path::new("abc"), "4266fd0c3e8e47f181d1f8e1abe04070a114d810b9b428bd5748da7838f9b062"),
        ("", Path::new(""), "c2cfa8e0d5b5aa206c035ba63332e9a1243b25282e156e07aa01ba0a58099dc3"),
    ] {
        assert_eq!(link_hash(text), expected, "{name:?}");
    }
}
