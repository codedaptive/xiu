// The file names ccting may have on PATH. On Windows a program is found by extension: `ccting.exe` first, then
// `ccting` with each other PATHEXT extension, in PATHEXT order.

/// The names to look for, in order; `windows` is the target, `pathext` the PATHEXT variable if set.
pub(crate) fn candidate_names(windows: bool, pathext: Option<&str>) -> Vec<String> {
    if !windows {
        return vec!["ccting".to_string()];
    }
    let others = pathext
        .into_iter()
        .flat_map(|list| list.split(';'))
        .map(str::trim)
        .filter(|extension| !extension.is_empty() && !extension.eq_ignore_ascii_case(".exe"))
        .map(|extension| format!("ccting{extension}"));
    std::iter::once("ccting.exe".to_string()).chain(others).collect()
}
