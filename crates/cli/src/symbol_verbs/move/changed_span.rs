pub(super) fn changed_span(old: &str, new: &str) -> edits::LinesChanged {
    let start = old.bytes().zip(new.bytes()).take_while(|(a, b)| a == b).count();
    let suffix = old.bytes().rev().zip(new.bytes().rev()).take_while(|(a, b)| a == b).count();
    edits::line_span(new, start, new.len() - suffix)
}
