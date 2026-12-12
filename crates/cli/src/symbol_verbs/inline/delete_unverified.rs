use super::inline_error;
use crate::answer::{Answer, Outcome};

pub(super) fn delete_unverified(answer: &ting::InlineCheckAnswer, name: &str) -> Result<(), Box<Answer>> {
    if let Some(site) = answer.call_sites.iter().find(|site| !site.verified) {
        return Err(inline_error(Outcome::Refused, format!(
            "the call at {} line {} is unverified, so `{name}` cannot be deleted", site.file, site.line
        )));
    }
    Ok(())
}
