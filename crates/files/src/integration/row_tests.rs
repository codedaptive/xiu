use super::answer_tests::Answer;
use std::path::Path;

pub(super) struct Row {
    pub name: &'static str,
    pub setup: fn(&Path, &Path),
    pub path: &'static str,
    pub absolute: bool,
    pub walls: Option<&'static str>,
    pub answers: [Answer; 3],
}

