pub fn moot_args(content: &str, root_id: &str) -> Vec<String> {
    [
        "query", "file_memory", "--json", "--content", content,
        "--subject", &format!("ccxiu {root_id}"),
        "--location", &format!("tools/ccxiu/{root_id}"),
        "--kind", "structured_json", "--sensitivity", "normal", "--exportability", "private",
    ].into_iter().map(str::to_owned).collect()
}
