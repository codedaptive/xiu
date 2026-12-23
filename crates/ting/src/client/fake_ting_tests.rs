// codechi:test zut
use crate::*;
use std::path::Path;

#[test]
fn fake_ting_records_parse_check_paths() {
    let rows = [
        ("no calls", None, vec![], vec![], None),
        ("two calls in order", None, vec!["a.rs", "b.rs"], vec!["a.rs", "b.rs"], None),
        ("error answer", Some(Err(TingError::NotAvailable)), vec!["a.rs"], vec!["a.rs"], Some(TingError::NotAvailable)),
    ];
    for (case, parse, calls, expected_paths, expected_error) in rows {
        let fake = FakeTing { parse, ..Default::default() };
        for path in calls {
            assert_eq!(fake.parse_check(Path::new("."), path, b"").err(), expected_error, "{case}");
        }
        assert_eq!(*fake.parse_check_paths.borrow(), expected_paths, "{case}");
    }
}
