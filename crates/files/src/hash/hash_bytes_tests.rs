// codechi:test zut
use super::hash_bytes;

#[test]
fn hash_bytes_known_values() {
    let binary: Vec<u8> = (0..=255).collect();
    let cases = [
        ("binary", binary.as_slice(), "40aff2e9d2d8922e47afd4648e6967497158785fbd1da870e7110266bf944880"),
        ("empty", &b""[..], "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        ("abc", &b"abc"[..], "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
    ];
    for (name, bytes, expected) in cases {
        assert_eq!(hash_bytes(bytes), expected, "{name}");
    }
}
