// Whether Ting is available, with the lookup and the probe passed in so the rule is tested without a real ccting.
use crate::decide::decide;
use crate::probe_args::probe_args;
use crate::probe_exit::ProbeExit;
use std::path::{Path, PathBuf};

/// Looks ccting up, and if found probes it once for availability; `decide` gives the answer.
pub(crate) fn available_with(
    lookup: impl FnOnce() -> Option<PathBuf>,
    run: impl Fn(&Path, &[&str]) -> ProbeExit,
) -> bool {
    match lookup() {
        None => decide(false, &[]),
        Some(ccting) => decide(true, &[run(&ccting, &probe_args(None))]),
    }
}
