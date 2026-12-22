// codechi:test zut
use super::leads_out_reason;

#[test]
fn leads_out_reason_rows() {
    for (path, expected) in [
        ("a.txt", "`a.txt` leads out of the repository."),
        ("out/gone/x.txt", "`out/gone/x.txt` leads out of the repository."),
    ] {
        assert_eq!(leads_out_reason(path), expected, "{path}");
    }
}
