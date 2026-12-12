// The crates of a move's modules and of the importing file, from Ting's C1 answers.

/// C1's crate of the old module's file, of the new module's file, and of the importing file; None where C1 gives
/// none (a Python file, a file outside a library's module tree). The Python writer does not read them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModuleCrates {
    pub old_module: Option<String>,
    pub new_module: Option<String>,
    pub file: Option<String>,
}
