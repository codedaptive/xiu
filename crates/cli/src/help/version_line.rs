/// The `--version` line: the binary's name and its version.
pub fn version_line() -> String {
    format!("ccxiu {}", env!("CARGO_PKG_VERSION"))
}
