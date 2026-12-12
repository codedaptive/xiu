// The availability rule as a pure function of whether ccting was found and how its probes exited. The exits stay
// classified (Zero, UnknownCommand, Other) so a different rule can be dropped in here alone.
use crate::probe_exit::ProbeExit;

/// True only when ccting was found, at least one probe ran, and every probe exited 0.
pub(crate) fn decide(found: bool, exits: &[ProbeExit]) -> bool {
    found && !exits.is_empty() && exits.iter().all(|exit| *exit == ProbeExit::Zero)
}
