/// Whether a counted text answer carries the tokens-saved line, by the first rule that decides:
/// `CCXIU_TOKENS_SAVED` (`variable`) set to `1` or `0`; else `savings_line` in the config; else a plain
/// `CODETEAM_SESSION` (`session`, already passed through `plain_session`) turns it on; else it is off.
pub fn line_switched_on(variable: Option<&str>, config: Option<bool>, session: Option<&str>) -> bool {
    match (variable, config) {
        (Some("1"), _) => true,
        (Some("0"), _) => false,
        (_, Some(on)) => on,
        _ => session.is_some(),
    }
}
