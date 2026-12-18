use super::MootContext;
use crate::answer::{Answer, Outcome, RefusalKind};
use crate::args::Verb;
use serde_json::Value;
use std::path::Path;

pub fn event_memory(answer: &Answer, exit: i32, context: &MootContext) -> Option<String> {
    if !matches!(exit, 1 | 3 | 4 | 5)
        && answer.recovered.is_empty()
        && answer.verb != Verb::Undo
        && answer.parse_checked
        && answer.ting_told
    {
        return None;
    }
    let kind = (answer.outcome == Outcome::Refused).then(|| answer.kind.unwrap_or(RefusalKind::Other).name());
    let mut languages: Vec<_> = answer.files.iter()
        .filter_map(|file| Path::new(&file.path).extension()?.to_str())
        .filter(|ext| !ext.is_empty())
        .collect();
    languages.sort_unstable();
    languages.dedup();
    Some(format!(
        concat!(
            r#"{{"format":1,"tool":"ccxiu","version":{},"time":{},"repository":{},"verb":{},"outcome":{},"exit":{},"#,
            r#""kind":{},"languages":{},"files":{},"recovered":{},"ting_told":{},"parse_checked":{},"session":{}}}"#
        ),
        Value::from(env!("CARGO_PKG_VERSION")),
        Value::from(context.time.as_str()),
        Value::from(context.repository.as_str()),
        Value::from(answer.verb.cli_name()),
        Value::from(answer.outcome.name()),
        exit,
        Value::from(kind),
        Value::from(languages),
        answer.files.len(),
        answer.recovered.len(),
        answer.ting_told,
        answer.parse_checked,
        Value::from(context.session.as_deref()),
    ))
}
