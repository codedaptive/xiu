use crate::answer::{answer_json, answer_text, Answer};

/// The answer as printed on stdout: one compact JSON line, or the text with the tokens-saved line when given.
pub fn render_answer(answer: &Answer, json: bool, line: Option<&str>) -> String {
    if json {
        format!("{}\n", answer_json(answer))
    } else {
        answer_text(answer, line)
    }
}
