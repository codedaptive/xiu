// The cli's question before any command that needs Ting: is Code Chi Ting there at all.
use crate::available_with::available_with;
use crate::locate_ccting::locate_ccting;
use crate::run_probe::run_probe;

/// True only when `ccting` is on PATH and `ccting --version` exits 0.
pub fn is_available() -> bool {
    available_with(locate_ccting, run_probe)
}
