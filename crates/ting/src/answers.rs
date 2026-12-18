use crate::answers_with::answers_with;
use crate::live_host::LiveHost;
use crate::locate_ccting::locate_ccting;
use crate::part::Part;
use crate::read_help::read_help;

pub fn answers(part: Part) -> bool {
    answers_with(part, || locate_ccting(&LiveHost), read_help)
}
