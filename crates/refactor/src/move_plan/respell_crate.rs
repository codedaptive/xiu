use super::{rust_code, use_rests};
use std::ops::Range;

pub(crate) fn respell_crate(lines: &[&str], lib: &str) -> Vec<String> {
    let mut source = lines.join("\n");
    let code = rust_code(&source);
    let Some(rest) = use_rests(&code).next() else {
        return lines.iter().map(|line| line.to_string()).collect();
    };
    let path = rest.trim_start();
    let offset = code.len() - path.len();
    for range in items(path).into_iter().rev() {
        let item = &path[range.clone()];
        if let Some((first, _)) = item.split_once("::").filter(|(first, _)| first.trim() == "crate") {
            let start = offset + range.start + first.len() - first.trim_start().len();
            source.replace_range(start..start + "crate".len(), lib);
        }
    }
    source.split('\n').map(str::to_owned).collect()
}

fn items(path: &str) -> Vec<Range<usize>> {
    if !path.starts_with('{') {
        return Vec::from_iter(std::iter::once(0..path.len()));
    }
    let mut ranges = Vec::new();
    let mut start = 1;
    let mut depth = 0;
    for (at, mark) in path.match_indices(['{', '}', ',']) {
        match mark {
            "{" => depth += 1,
            "}" if depth == 1 => {
                ranges.push(start..at);
                break;
            }
            "}" => depth -= 1,
            "," if depth == 1 => {
                ranges.push(start..at);
                start = at + 1;
            }
            _ => {}
        }
    }
    ranges
}
