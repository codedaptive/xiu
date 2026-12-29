use super::inline_language::InlineLanguage;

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
    "concat", "stringify", "dbg", "debug_assert_eq", "debug_assert_ne", "format_args",
    "env", "option_env",
    "cfg", "compile_error", "thread_local", "is_x86_feature_detected", "try",
];

const PYTHON: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "del", "elif", "else", "for",
    "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise",
    "return", "try", "while", "with", "yield",
    "abs", "all", "any", "ascii", "bin", "bool", "bytearray", "bytes", "callable", "chr", "classmethod",
    "complex", "dict", "divmod", "enumerate", "filter", "float", "format", "frozenset", "getattr",
    "hasattr", "hash", "hex", "id", "input", "int", "isinstance", "issubclass", "iter", "len", "list",
    "map", "max", "min", "next", "object", "oct", "ord", "pow", "print", "property", "range", "repr",
    "reversed", "round", "set", "setattr", "slice", "sorted", "staticmethod", "str", "sum",
    "tuple", "type", "zip", "aiter", "anext", "breakpoint", "compile", "delattr",
    "memoryview", "open", "copyright", "credits", "exit", "help",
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

const GO: &[&str] = &[
    "true", "false", "nil", "bool", "byte", "complex64", "complex128", "error", "float32", "float64",
    "int", "int8", "int16", "int32", "int64", "rune", "string", "uint", "uint8", "uint16", "uint32",
    "uint64", "uintptr", "any", "comparable", "append", "cap", "clear", "close", "complex", "copy", "delete",
    "imag", "len", "make", "max", "min", "new", "panic", "print", "println", "real", "recover", "map", "chan",
];

const SWIFT: &[&str] = &[
    "true", "false", "nil", "as", "is", "try", "Bool", "Character", "String", "Double", "Float", "Int",
    "Int8", "Int16", "Int32", "Int64", "UInt", "UInt8", "UInt16", "UInt32", "UInt64", "Array", "Dictionary",
    "Set", "Optional", "Result", "abs", "min", "max", "print", "debugPrint", "zip", "stride", "type", "Swift",
];

const TYPESCRIPT: &[&str] = &[
    "true", "false", "null", "undefined", "as", "is", "new", "typeof", "instanceof", "in", "void", "string",
    "boolean", "number", "bigint", "symbol", "object", "any", "unknown", "never", "NaN", "Infinity", "Math",
    "JSON", "Number", "String", "Boolean", "BigInt", "Symbol", "Array", "Object", "Map", "Set", "RegExp",
    "Error", "Date", "Promise", "parseInt", "parseFloat", "isFinite", "isNaN",
];

pub(super) fn known_name(name: &str, macro_call: bool, language: InlineLanguage) -> bool {
    match language {
        InlineLanguage::Rust if macro_call => RUST_MACROS.contains(&name),
        InlineLanguage::Rust => RUST.contains(&name),
        InlineLanguage::Python => PYTHON.contains(&name),
        InlineLanguage::Go => GO.contains(&name),
        InlineLanguage::Swift => SWIFT.contains(&name),
        InlineLanguage::TypeScript => TYPESCRIPT.contains(&name),
    }
}
