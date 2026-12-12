use super::language::Language;

const RUST: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "static", "struct", "trait", "true", "type", "unsafe", "use", "where", "while",
    "bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64",
    "u128", "usize", "f32", "f64",
    "Option", "Some", "None", "Result", "Ok", "Err", "Box", "Vec", "String", "ToString", "ToOwned",
    "Clone", "Copy", "Default", "Drop", "Eq", "PartialEq", "Ord", "PartialOrd", "Iterator",
    "FromIterator", "IntoIterator", "DoubleEndedIterator", "ExactSizeIterator", "Extend", "Into", "From", "TryInto",
    "TryFrom", "AsRef", "AsMut", "Fn", "FnMut", "FnOnce", "Send", "Sync", "Sized", "Unpin", "drop",
    "std", "core", "alloc",
];

const RUST_MACROS: &[&str] = &[
    "format", "vec", "println", "print", "eprintln", "eprint", "assert", "assert_eq", "assert_ne",
    "debug_assert", "panic", "matches", "write", "writeln", "todo", "unimplemented", "unreachable",
    "concat", "stringify", "dbg", "debug_assert_eq", "debug_assert_ne", "format_args", "include",
    "include_bytes", "include_str", "env", "option_env",
    "cfg", "compile_error", "thread_local", "is_x86_feature_detected", "try",
];

const PYTHON: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "del", "elif", "else", "for",
    "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise",
    "return", "try", "while", "with", "yield",
    "abs", "all", "any", "ascii", "bin", "bool", "bytearray", "bytes", "callable", "chr", "classmethod",
    "complex", "dict", "dir", "divmod", "enumerate", "filter", "float", "format", "frozenset", "getattr",
    "hasattr", "hash", "hex", "id", "input", "int", "isinstance", "issubclass", "iter", "len", "list",
    "map", "max", "min", "next", "object", "oct", "ord", "pow", "print", "property", "range", "repr",
    "reversed", "round", "set", "setattr", "slice", "sorted", "staticmethod", "str", "sum", "super",
    "tuple", "type", "vars", "zip", "aiter", "anext", "breakpoint", "compile", "delattr", "eval",
    "exec", "globals", "locals", "memoryview", "open", "copyright", "credits", "exit", "help",
    "license", "quit", "__build_class__", "__debug__", "__import__",
    "Ellipsis", "NotImplemented",
    "BaseException", "BaseExceptionGroup", "Exception", "ExceptionGroup", "GeneratorExit",
    "KeyboardInterrupt", "SystemExit", "ArithmeticError", "FloatingPointError", "OverflowError",
    "ZeroDivisionError", "AssertionError", "AttributeError", "BufferError", "EOFError", "ImportError",
    "ModuleNotFoundError", "LookupError", "IndexError", "KeyError", "MemoryError", "NameError",
    "UnboundLocalError", "OSError", "EnvironmentError", "IOError", "BlockingIOError", "ChildProcessError",
    "ConnectionError", "BrokenPipeError", "ConnectionAbortedError", "ConnectionRefusedError",
    "ConnectionResetError", "FileExistsError", "FileNotFoundError", "InterruptedError", "IsADirectoryError",
    "NotADirectoryError", "PermissionError", "ProcessLookupError", "TimeoutError", "ReferenceError",
    "RuntimeError", "NotImplementedError", "RecursionError", "StopAsyncIteration", "StopIteration",
    "SyntaxError", "IndentationError", "TabError", "SystemError", "TypeError", "ValueError", "UnicodeError",
    "UnicodeDecodeError", "UnicodeEncodeError", "UnicodeTranslateError", "Warning", "BytesWarning",
    "DeprecationWarning", "EncodingWarning", "FutureWarning", "ImportWarning", "PendingDeprecationWarning",
    "ResourceWarning", "RuntimeWarning", "SyntaxWarning", "UnicodeWarning", "UserWarning",
];

pub(super) fn known_name(name: &str, macro_call: bool, language: Language) -> bool {
    match language {
        Language::Rust if macro_call => RUST_MACROS.contains(&name),
        Language::Rust => RUST.contains(&name),
        Language::Python => PYTHON.contains(&name),
    }
}
