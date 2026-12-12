pub(super) fn match_line_endings(text: &str, content: &[u8]) -> String {
    if !text.contains('\n') {
        return text.to_owned();
    }
    let normalized = text.replace("\r\n", "\n");
    match content.iter().position(|&byte| byte == b'\n') {
        Some(i) if content[..i].ends_with(b"\r") => normalized.replace('\n', "\r\n"),
        _ => normalized,
    }
}
