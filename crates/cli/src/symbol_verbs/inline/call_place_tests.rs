// codechi:test rit
use super::call_place;
use crate::answer::Outcome;
use refactor::CallPlace;
use ting::CallSite;

#[test]
fn call_place_maps_utf16_and_keeps_both_flags() {
    let content = "a\r\n𐐀 fun()".as_bytes();
    let site = CallSite {
        file: "x.py".into(), line: 2, col: 3, end_col: 6, verified: false, side_effects: true, kind: None,
    };
    assert_eq!(call_place(content, &site).unwrap(), CallPlace {
        start_byte: 8, end_byte: 11, verified: false, side_effects: true,
    });
    let error = call_place(content, &CallSite { col: 1, ..site }).unwrap_err();
    assert_eq!(error.outcome, Outcome::Refused);
    assert_eq!(error.reason.as_deref(), Some("x.py:2: invalid call span"));
}
