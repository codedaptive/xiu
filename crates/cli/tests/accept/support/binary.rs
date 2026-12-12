//! Where the built ccxiu is, if it was built.

/// The built binary's path. `option_env!` rather than `env!`: the target still compiles when the package has no
/// `ccxiu` binary target, and then every item reports "not run".
pub fn binary() -> Option<&'static str> {
    option_env!("CARGO_BIN_EXE_ccxiu")
}
