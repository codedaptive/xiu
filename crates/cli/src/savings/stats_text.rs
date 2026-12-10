use serde_json::Value;

use super::with_commas::with_commas;

/// The `stats` answer as text, from the JSON `stats_json` gives: a heading, one line per repository, the total,
/// how the figures are counted, and the next step. Each line ends in a newline.
pub fn stats_text(stats: &Value) -> String {
    let text = |key: &str| stats[key].as_str().unwrap_or_default().to_string();
    let mut lines = vec![format!("stats: tokens saved since {} (estimates)", text("since"))];
    let repos = stats["repos"].as_array().map(Vec::as_slice).unwrap_or_default();
    for repo in repos {
        lines.push(format!("{}: {}", repo["repo"].as_str().unwrap_or_default(), sums(repo)));
    }
    lines.push(format!("total: {}", sums(&stats["total"])));
    lines.push(format!("estimate: {}", text("estimate")));
    lines.push("next: ccxiu stats --since 30d to look further back".to_string());
    lines.join("\n") + "\n"
}

/// `<calls> calls, <N> tokens saved` of one repository's or the total's object.
fn sums(object: &Value) -> String {
    let number = |key: &str| object[key].as_u64().unwrap_or_default();
    format!("{} calls, {} tokens saved", number("calls"), with_commas(number("tokens_saved")))
}
