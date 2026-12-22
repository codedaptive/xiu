use crate::has_whole_name::has_whole_name;
use crate::language::Language;
use crate::line_comment_start::line_comment_start;
use super::import_line_number::import_line_number;
use super::parse_rust_use::parse_rust_use;
use super::rust_use::RustUse;
use super::ImportRefusal;
use ting::ImportLine;

pub(crate) fn rust_read_touching(
    words: &[String],
    old: &str,
    imports: &[ImportLine],
) -> Result<Vec<(usize, RustUse)>, ImportRefusal> {
    let glob = format!("{old}::*");
    (imports.iter())
        .filter(|import| {
            let code = import.text.split('\n')
                .map(|line| &line[..line_comment_start(line, Language::Rust).unwrap_or(line.len())])
                .collect::<Vec<_>>().join("\n");
            words.iter().any(|word| import.names.contains(word) || has_whole_name(code.as_bytes(), word))
                || globs(&code, &glob)
        })
        .map(|import| parse_rust_use(import).map(|parsed| (import_line_number(import), parsed)))
        .collect()
}

fn globs(code: &str, glob: &str) -> bool {
    let Some((_, tree)) = code.split_once("use ") else { return false };
    let mut prefixes = vec![String::new()];
    let mut path = String::new();
    let chars = tree.chars().take_while(|c| *c != ';').filter(|c| !c.is_whitespace());
    for c in chars.chain([',']) {
        if !matches!(c, '{' | '}' | ',') {
            path.push(c);
            continue;
        }
        let full = format!("{}{path}", prefixes.last().map_or("", String::as_str));
        if c == '{' {
            prefixes.push(full);
        } else if full == glob {
            return true;
        } else if c == '}' {
            prefixes.pop();
        }
        path.clear();
    }
    false
}
