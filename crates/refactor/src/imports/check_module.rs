use super::matches_module::matches_module;
use crate::MoveInput;

pub(super) fn check_module(input: &MoveInput<'_>, name: &str, expected: &str) -> Result<(), String> {
    let mut matches = input.modules.values().filter(|module| matches_module(module, name));
    if matches.next().is_some_and(|module| module.file == expected) && matches.next().is_none() {
        return Ok(());
    }
    Err(format!("{name} does not identify {expected} uniquely"))
}
