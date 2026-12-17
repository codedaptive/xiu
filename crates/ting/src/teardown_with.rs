use crate::TeardownReport;
use std::process::Output;

const MARKERS: [&str; 2] = ["server.pid", "builder.pid"];

pub(crate) fn teardown_with(
    has_marker: impl Fn(&str) -> bool,
    stop: impl FnOnce() -> Result<Output, String>,
    remove: impl FnOnce() -> Result<(), String>,
) -> TeardownReport {
    let stop = MARKERS.into_iter().any(&has_marker).then(stop);
    let remaining: Vec<_> = MARKERS.into_iter().filter(|name| has_marker(name)).collect();
    let removed = if remaining.is_empty() { remove() } else { Ok(()) };
    TeardownReport { stop, remaining, removed }
}
