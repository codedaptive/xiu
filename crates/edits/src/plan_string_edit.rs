use crate::{line_span, PlanRefusal, StringEditPlan};

pub(crate) fn plan_string_edit(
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
    let end = new_text.len() - (text.len() - last - old_string.len());
    Ok(StringEditPlan { lines_changed: line_span(&new_text, first, end), new_text })
}
