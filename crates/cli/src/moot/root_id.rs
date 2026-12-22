pub fn root_id(root: &str) -> String {
    files::hash_bytes(root.as_bytes())[..16].to_owned()
}
