use crate::client::Part;
use crate::client::answers_with;
use crate::client::read_help;
use crate::process::LiveHost;
use crate::process::locate_ccting;

pub fn answers(part: Part) -> bool {
    answers_with(part, || locate_ccting(&LiveHost), read_help)
}
