/// The session name when it is a plain file name on every platform, so it can key the session's records;
/// None when it is missing, empty, or holds `/`, `\`, `:`, NUL or `..`.
pub fn plain_session(value: Option<&str>) -> Option<&str> {
    value.filter(|v| !v.is_empty() && !v.contains(['/', '\\', ':', '\0']) && !v.contains(".."))
}
