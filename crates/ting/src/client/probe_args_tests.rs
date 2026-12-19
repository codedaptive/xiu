// codechi:test zut
use crate::client::probe_args;

#[test]
fn probe_args_rows() {
    assert_eq!(probe_args(), ["--help"]);
}
