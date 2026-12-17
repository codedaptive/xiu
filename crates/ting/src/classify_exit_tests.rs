// codechi:test zit
use crate::classify_exit::classify_exit;
use crate::probe_exit::ProbeExit;

#[test]
fn classify_exit_rows() {
    let rows = [
        (Some(0), ProbeExit::Zero),
        (Some(1), ProbeExit::UnknownCommand),
        (Some(2), ProbeExit::Other),
        (Some(127), ProbeExit::Other),
        (None, ProbeExit::Other),
    ];
    for (code, expected) in rows {
        assert_eq!(classify_exit(code), expected, "code {code:?}");
    }
}
