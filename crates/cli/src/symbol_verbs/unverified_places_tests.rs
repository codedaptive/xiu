// codechi:test zut
use super::unverified_places;
use crate::answer::Unverified;
use serde_json::json;

#[test]
fn only_unverified_non_test_names_in_order() {
    let refs = serde_json::from_value(json!({"id":"f", "files":[], "completeness":{"complete":false}, "places":[
        {"file":"b","line":5,"col":0,"end_col":1,"verified":false,"kind":"use"},
        {"file":"b","line":6,"col":1,"end_col":2,"verified":true,"kind":"definition"},
        {"file":"a","line":1,"col":0,"end_col":1,"verified":false,"kind":"test-name"},
        {"file":"a","line":3,"col":4,"end_col":5,"verified":false,"kind":"import"}
    ]})).unwrap();
    assert_eq!(unverified_places(&refs), vec![
        Unverified { file: "b".into(), line: 5, column: 0 },
        Unverified { file: "a".into(), line: 3, column: 4 },
    ]);
}
