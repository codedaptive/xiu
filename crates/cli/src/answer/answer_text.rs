use super::Answer;

/// The answer as plain text, one item per line, with the tokens-saved line (when given) just before the closing
/// `next:` line. Each record kept whole under the walls gets a line `kept: batch <id> outside the walls: <paths>`,
/// its outside paths separated by spaces, after the recovered lines.
pub fn answer_text(answer: &Answer, savings_line: Option<&str>) -> String {
    let mut lines = vec![format!("{}: {}", answer.verb.cli_name(), answer.outcome.name())];
    for file in &answer.files {
        lines.push(match &file.new_hash {
            Some(hash) => format!("file {} {hash}", file.path),
            None => format!("file {}", file.path),
        });
    }
    lines.extend(answer.batch_id.iter().map(|id| format!("batch_id: {id}")));
    lines.extend(answer.reason.iter().map(|reason| format!("reason: {reason}")));
    lines.extend(answer.candidates.iter().map(|candidate| format!("candidate: {candidate}")));
    lines.extend(answer.recovered.iter().map(|recovered| {
        let action = if recovered.planned { "would be undone" } else { "undone" };
        format!("recovered: batch {} {action}", recovered.batch_id)
    }));
    lines.extend(
        answer.kept.iter().map(|kept| format!("kept: batch {} outside the walls: {}", kept.batch_id, kept.paths.join(" "))),
    );
    lines.extend(savings_line.map(str::to_string));
    lines.push(format!("next: {}", answer.next));
    lines.join("\n") + "\n"
}
