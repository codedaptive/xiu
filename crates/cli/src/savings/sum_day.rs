use super::{counted, DaySummary};

pub fn sum_day(log_text: &str, folder: &str, day: &str) -> DaySummary {
    let mut summary = DaySummary::default();
    for (time, repo, verb, saved) in log_text.lines().filter_map(counted) {
        if repo != folder || !time.starts_with(day) {
            continue;
        }
        let Some(verb) = verb else { continue };
        *summary.calls.entry(verb).or_default() += 1;
        summary.tokens_saved = summary.tokens_saved.saturating_add(saved);
    }
    summary
}
