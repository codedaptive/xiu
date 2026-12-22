// codechi:test zut
use crate::rename_test_name::rename_test_name;

#[test]
fn rename_test_name_rows() {
    let rows: [(&str, &str, &str, Option<&str>); 9] = [
        ("test_get_works", "get", "fetch", Some("test_fetch_works")),
        ("test_Get", "Get", "Fetch", Some("test_Fetch")),
        ("test_GetUser", "Get", "Fetch", None),
        ("test_get", "Get", "Fetch", None),
        ("get_get", "get", "fetch", Some("fetch_fetch")),
        ("Get", "Get", "Fetch", Some("Fetch")),
        ("test_getter_get", "get", "fetch", Some("test_getter_fetch")),
        ("test_get", "", "fetch", None),
        ("test_works", "get", "fetch", None),
    ];
    for (name, old, new, expected) in rows {
        assert_eq!(
            rename_test_name(name, old, new).as_deref(),
            expected,
            "name {name}, old {old}, new {new}"
        );
    }
}
