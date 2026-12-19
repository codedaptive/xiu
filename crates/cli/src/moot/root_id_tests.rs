// codechi:test zut
use super::root_id;

#[test]
fn first_sixteen_sha256_digits() {
    assert_eq!(root_id("/repo"), "816fc349d3faebf8");
}
