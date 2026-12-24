use std::path::Path;

pub fn source_language(path: &str) -> Result<&'static str, String> {
    let extension = Path::new(path)
        .file_name()
        .and_then(|s| s.to_str())
        .and_then(|name| name.rsplit_once('.'))
        .map(|(_, ext)| ext)
        .unwrap_or_default();
    let language = match extension.to_ascii_lowercase().as_str() {
        "rs" => return Ok("rust"),
        "py" | "pyw" | "pyi" => return Ok("python"),
        "ts" | "mts" | "cts" => "typescript",
        "tsx" => "tsx",
        "ets" => "arkts",
        "js" | "mjs" | "cjs" | "xsjs" | "xsjslib" => "javascript",
        "jsx" => "jsx",
        "go" => "go",
        "java" => "java",
        "c" | "h" => "c",
        "cpp" | "cc" | "cxx" | "hpp" | "hxx" | "metal" | "cu" | "cuh" => "cpp",
        "cs" => "csharp",
        "cshtml" | "razor" => "razor",
        "php" | "module" | "install" | "theme" | "inc" => "php",
        "yml" | "yaml" => "yaml",
        "twig" => "twig",
        "rb" | "rake" => "ruby",
        "swift" => "swift",
        "kt" | "kts" => "kotlin",
        "dart" => "dart",
        "liquid" => "liquid",
        "svelte" => "svelte",
        "vue" => "vue",
        "astro" => "astro",
        "r" => "r",
        "pas" | "dpr" | "dpk" | "lpr" | "dfm" | "fmx" => "pascal",
        "scala" | "sc" => "scala",
        "lua" => "lua",
        "luau" => "luau",
        "m" | "mm" => "objc",
        "sol" => "solidity",
        "cfc" | "cfm" => "cfml",
        "cfs" => "cfscript",
        "nix" => "nix",
        "xml" => "xml",
        "cbl" | "cob" | "cobol" | "cpy" => "cobol",
        "vb" => "vbnet",
        "erl" | "hrl" | "escript" => "erlang",
        "properties" => "properties",
        "tf" | "tfvars" | "tofu" => "terraform",
        "" => "files without an extension",
        _ => return Err(extension.to_lowercase()),
    };
    Err(language.into())
}
