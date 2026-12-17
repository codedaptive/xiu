// codechi:test zut
use super::version_line;

#[test]
fn version_line_is_the_binary_and_the_crate_version() {
    // The version is the workspace's, so the expected line follows Cargo.toml rather than a fixed number.
    assert_eq!(version_line(), concat!("ccxiu ", env!("CARGO_PKG_VERSION")));
}
