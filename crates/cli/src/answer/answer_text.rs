use super::Answer;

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
    for candidate in &answer.candidates {
        lines.push(format!("candidate: {} ({}:{})", candidate.id, candidate.file, candidate.start_line));
    }
    for place in &answer.unverified {
        lines.push(format!("unverified: {}:{}:{}", place.file, place.line, place.column));
    }
    lines.extend(answer.chain.iter().map(|id| format!("chain: {id}")));
    lines.extend(answer.removed.iter().map(|id| format!("removed: {id}")));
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
