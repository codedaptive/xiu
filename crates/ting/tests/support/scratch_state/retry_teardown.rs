use super::TeardownReport;
use std::time::Duration;

pub fn retry_teardown(
    mut teardown: impl FnMut() -> TeardownReport,
    mut wait: impl FnMut(Duration),
    step: Duration,
    budget: Duration,
) -> TeardownReport {
    let mut waited = Duration::ZERO;
    let mut report = teardown();
    while !report.remaining.is_empty() && waited + step <= budget {
        wait(step);
        waited += step;
        report = teardown();
    }
    report
}
