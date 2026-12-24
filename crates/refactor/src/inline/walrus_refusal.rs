use super::form::Form;
use crate::matches_whole_name::matches_whole_name;
use std::ops::Range;
use ting::InlineParam;

pub(super) fn walrus_refusal(
    forms: &[Form], params: &[InlineParam], content: &str, call: Range<usize>, site: &str,
) -> Option<String> {
    for target in forms.iter().filter(|form| form.call_site).flat_map(|form| &form.names) {
        if params.iter().any(|p| p.name.as_ref() == Some(target)) {
            return Some(format!("binds `{target}` with `:=`, which is a parameter"));
        }
        if content.match_indices(target).any(|(start, _)| {
            !call.contains(&start) && matches_whole_name(content.as_bytes(), start, start + target.len(), target, false)
        }) {
            return Some(format!("binds `{target}` with `:=`, which the calling code names outside the call at {site}"));
        }
    }
    None
}
