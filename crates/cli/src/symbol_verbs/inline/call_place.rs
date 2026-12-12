use super::inline_error;
use crate::answer::{Answer, Outcome};
use crate::symbol_verbs::rename::place_span;
use refactor::CallPlace;
use ting::CallSite;

pub(super) fn call_place(content: &[u8], site: &CallSite) -> Result<CallPlace, Box<Answer>> {
    let Some((start_byte, end_byte)) = place_span(content, site.line, site.col, site.end_col) else {
        return Err(inline_error(Outcome::Refused, format!("{}:{}: invalid call span", site.file, site.line)));
    };
    Ok(CallPlace { start_byte, end_byte, verified: site.verified, side_effects: site.side_effects })
}
