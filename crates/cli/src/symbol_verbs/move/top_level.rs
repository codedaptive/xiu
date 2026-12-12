use ting::FileSymbol;

pub(super) fn top_level(file: &str, item: &FileSymbol) -> bool {
    let qualified = item.id.strip_prefix(file).and_then(|s| s.strip_prefix("::")).unwrap_or(&item.name);
    !qualified.contains("::") && !qualified.contains('.')
}
