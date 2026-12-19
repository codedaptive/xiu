use serde_json::Value;

pub(crate) fn counted(line: &str) -> Option<(String, String, Option<String>, u64)> {
    let row: Value = serde_json::from_str(line).ok()?;
    let time = row["time"].as_str()?;
    let folder = row["folder"].as_str()?;
    let verb = row["verb"].as_str().map(str::to_owned);
    let baseline = row["baseline_tokens"].as_u64()?;
    let output = row["output_tokens"].as_u64()?;
    Some((time.to_owned(), folder.to_owned(), verb, baseline.saturating_sub(output)))
}
