// codechi:test zut
use super::{exit_code_for, ExitCode};
use crate::answer::Outcome;

#[test]
fn exit_code_for_maps_each_outcome() {
    let rows = [
        (Outcome::Written, ExitCode::Done),
        (Outcome::Planned, ExitCode::Done),
        (Outcome::Refused, ExitCode::Refused),
        (Outcome::Unavailable, ExitCode::Unavailable),
        (Outcome::Stale, ExitCode::Stale),
        (Outcome::Failed, ExitCode::DiskFailed),
    ];
    for (outcome, code) in rows {
        assert_eq!(exit_code_for(outcome), code, "{outcome:?}");
    }
}
