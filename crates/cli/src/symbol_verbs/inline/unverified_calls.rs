use crate::answer::Unverified;
use ting::InlineCheckAnswer;

pub(super) fn unverified_calls(answer: &InlineCheckAnswer) -> Vec<Unverified> {
    answer.call_sites.iter().filter(|site| !site.verified).map(|site| Unverified {
        file: site.file.clone(), line: site.line, column: site.col,
    }).collect()
}
