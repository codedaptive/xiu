use std::path::Path;

pub fn source_language(path: &str) -> Result<&'static str, String> {
    let extension = Path::new(path).extension().and_then(|s| s.to_str()).unwrap_or_default();
    let language = match extension {
        "rs" => return Ok("rust"),
        "py" | "pyi" => return Ok("python"),
        "ts" | "tsx" => "typescript",
        "js" | "jsx" | "mjs" | "cjs" => "javascript",
        "kt" => "kotlin",
        "rb" => "ruby",
        "cs" => "csharp",
        "h" => "c",
        "cc" | "cxx" | "hpp" => "cpp",
        "" => "files without an extension",
        other => other,
    };
    Err(language.into())
}
