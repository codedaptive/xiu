use super::answer::Answer;
use crate::{FilesError, TargetOp};
use std::path::Path;

#[derive(Debug, PartialEq, Eq)]
enum Shape { Ok, Refused(String), Exists(String), Missing }

pub(super) fn assert_answer(
    name: &str, op: TargetOp, answer: Answer, results: Vec<(Result<(), FilesError>, &Path)>,
) {
    let mut shapes = Vec::new();
    for (result, path) in results {
        let shape = match result {
            Ok(()) => Shape::Ok,
            Err(error) => match &error {
                FilesError::Refused { path: actual, reason, .. } => {
                    assert_eq!(actual, path, "{name} {op:?}: refusal path");
                    #[cfg(unix)]
                    if matches!(answer, Answer::LeadsOut(_)) {
                        assert!(error.is_outside_root(), "{name} {op:?}: not outside root");
                    }
                    Shape::Refused(reason.clone())
                }
                FilesError::Exists { path: actual, folder: _ } => {
                    assert_eq!(actual, path, "{name} {op:?}: exists path");
                    let display = error.to_string();
                    let prefix = path.display().to_string();
                    Shape::Exists(display.strip_prefix(&prefix).unwrap().to_string())
                }
                FilesError::Missing { path: actual } => {
                    assert_eq!(actual, path, "{name} {op:?}: missing path");
                    Shape::Missing
                }
                other => panic!("{name} {op:?}: unexpected result {other:?}"),
            },
        };
        let matches = match (answer, &shape) {
            (Answer::Ok, Shape::Ok) | (Answer::Missing, Shape::Missing) => true,
            (Answer::Exists(expected), Shape::Exists(display)) => display == expected,
            (Answer::RefusedPrefix(prefix), Shape::Refused(reason)) => reason.starts_with(prefix),
            (Answer::RefusedExact(expected), Shape::Refused(reason)) => reason == expected,
            #[cfg(unix)]
            (Answer::LeadsOut(expected), Shape::Refused(reason)) => reason == expected,
            _ => false,
        };
        assert!(matches, "{name} {op:?}: expected {answer:?}, got {shape:?}");
        shapes.push(shape);
    }
    assert!(shapes.windows(2).all(|pair| pair[0] == pair[1]), "{name} {op:?}: answers differ: {shapes:?}");
}
