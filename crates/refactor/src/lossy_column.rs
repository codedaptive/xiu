pub fn lossy_column(bytes: &[u8], raw: usize) -> usize {
    String::from_utf8_lossy(&bytes[..raw.min(bytes.len())]).len()
}
