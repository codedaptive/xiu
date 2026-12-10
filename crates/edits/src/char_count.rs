/// The number of characters in `bytes` read as UTF-8, each invalid sequence counted as one replacement character;
/// 0 for None (no file).
pub(crate) fn char_count(bytes: Option<&[u8]>) -> u64 {
    bytes.map_or(0, |bytes| u64::try_from(String::from_utf8_lossy(bytes).chars().count()).unwrap_or(u64::MAX))
}
