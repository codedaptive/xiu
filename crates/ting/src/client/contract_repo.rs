pub const CONTRACT_REPO: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
    ("src/lib.rs", concat!(
        "use std::cmp::max;\n",
        "pub mod other;\n",
        "fn plus_one(x: i32) -> i32 { x + 1 }\n",
        "pub fn caller() -> i32 { max(0, plus_one(4)) }\n",
        "pub fn duplicate() {}\n",
    )),
    ("src/other.rs", "pub fn duplicate() {}\n"),
];
