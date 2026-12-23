// codechi:test zut
use super::ExitCode;

#[test]
fn number_gives_each_codes_exit_status() {
    let rows = [
        (ExitCode::Done, 0),
        (ExitCode::Refused, 1),
        (ExitCode::Usage, 2),
        (ExitCode::Unavailable, 3),
        (ExitCode::Stale, 4),
        (ExitCode::DiskFailed, 5),
    ];
    for (code, number) in rows {
        assert_eq!(code.number(), number, "{code:?}");
    }
}
