use crate::{line_span, PlanRefusal, StringEditPlan};

/// Plans an `edit-file` change in memory: replaces the exact, non-overlapping occurrences of `old_string` in `text`
/// with `new_string`. Refused when `old_string` is empty, not found, or found more than once without
/// `replace_all`. The changed lines run from the first replacement to the last, in the new text. `text` comes in
/// one line-ending form; matching across endings is the caller's job.
pub fn plan_string_edit(
    text: &str,
    old_string: &str,
    new_string: &str,
    replace_all: bool,
) -> Result<StringEditPlan, PlanRefusal> {
    if old_string.is_empty() {
        return Err(PlanRefusal::EmptyOldString);
    }
    let hits: Vec<usize> = text.match_indices(old_string).map(|(at, _)| at).collect();
    let (Some(&first), Some(&last)) = (hits.first(), hits.last()) else {
        return Err(PlanRefusal::NotFound);
    };
    if hits.len() > 1 && !replace_all {
        return Err(PlanRefusal::Ambiguous { count: hits.len() });
    }
    let new_text = text.replace(old_string, new_string);
    // Everything after the last hit is unchanged, so the last replacement ends that far before the new end.
    let end = new_text.len() - (text.len() - last - old_string.len());
    Ok(StringEditPlan { lines_changed: line_span(&new_text, first, end), new_text })
}
