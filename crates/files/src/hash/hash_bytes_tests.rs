// codechi:test zut
//! hash_bytes against the published SHA-256 values.

use super::hash_bytes;

#[test]
fn hash_bytes_known_values() {
    let cases = [
        ("empty", &b""[..], "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        ("abc", &b"abc"[..], "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
    ];
    for (name, bytes, expected) in cases {
        assert_eq!(hash_bytes(bytes), expected, "{name}");
    }
}
