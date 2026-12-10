// The cli's question before a command that needs one part of docs/spec/SPEC-ting-xiu.md: does Ting answer it.
use crate::answers_with::answers_with;
use crate::locate_ccting::locate_ccting;
use crate::part::Part;
use crate::read_help::read_help;

/// True only when `ccting` is on PATH, `ccting --help` exits 0 and its Commands table lists every command of `part`.
pub fn answers(part: Part) -> bool {
    answers_with(part, locate_ccting, read_help)
}
