// Whether Ting answers a part, with the lookup and the probe passed in so the rule is tested without a real ccting.
use crate::decide::decide;
use crate::part::Part;
use crate::probe_args::probe_args;
use crate::probe_exit::ProbeExit;
use std::path::{Path, PathBuf};

/// Looks ccting up, and if found probes each command of `part`; `decide` gives the answer.
pub(crate) fn answers_with(
    part: Part,
    lookup: impl FnOnce() -> Option<PathBuf>,
    run: impl Fn(&Path, &[&str]) -> ProbeExit,
) -> bool {
    match lookup() {
        None => decide(false, &[]),
        Some(ccting) => decide(
            true,
            &part
                .commands()
                .iter()
                .map(|command| run(&ccting, &probe_args(Some(command))))
                .collect::<Vec<_>>(),
        ),
    }
}
