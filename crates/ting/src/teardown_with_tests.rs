// codechi:test zut
use crate::teardown_with::teardown_with;
use std::cell::RefCell;
use std::collections::HashSet;

#[test]
fn teardown_with_rows() {
    let rows = [
        ("empty", None, false, false, false, vec![], true, Ok(())),
        ("cleared", Some("server.pid"), true, false, true, vec![], true, Ok(())),
        ("kept", Some("builder.pid"), false, false, true, vec!["builder.pid"], false, Ok(())),
        ("remove fails", Some("server.pid"), true, true, true, vec![], true, Err("stub remove")),
    ];
    for (case, marker, clear, fail, expect_stop, remaining, expect_remove, removed) in rows {
        let markers = RefCell::new(marker.into_iter().collect::<HashSet<_>>());
        let mut stopped = false;
        let mut attempted = false;
        let report = teardown_with(
            |name| markers.borrow().contains(name),
            || {
                stopped = true;
                if clear {
                    markers.borrow_mut().clear();
                }
                Err("stub stop".into())
            },
            || {
                attempted = true;
                if fail { Err("stub remove".into()) } else { Ok(()) }
            },
        );
        assert_eq!(stopped, expect_stop, "{case}: stop called");
        assert_eq!(report.stop.is_some(), expect_stop, "{case}: stop reported");
        assert_eq!(report.remaining, remaining, "{case}: markers");
        assert_eq!(attempted, expect_remove, "{case}: remove called");
        assert_eq!(report.removed, removed.map_err(String::from), "{case}: removal result");
    }
}
