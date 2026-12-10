// The cli's question before a command that needs one part of docs/spec/SPEC-ting-xiu.md: does Ting answer it.
use crate::answers_with::answers_with;
use crate::locate_ccting::locate_ccting;
use crate::part::Part;
use crate::run_probe::run_probe;

/// True only when `ccting` is on PATH and `ccting <cmd> --help` exits 0 for every command of `part`.
pub fn answers(part: Part) -> bool {
    answers_with(part, locate_ccting, run_probe)
}
