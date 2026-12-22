// codechi:test zut
use super::merge_member;
use crate::answer::{file_answer, ting_catch_up, FileChange, Outcome};
use crate::args::Verb;
use edits::LinesChanged;

#[test]
fn merge_member_keeps_files_notes_and_only_missed_notifications() {
    for (missed, flags, checked, told, expected) in [
        ([true, false], [false, true], false, false, "ccting changed root.py once"),
        ([false, true], [false, true], false, false, "ccting changed mid.py once"),
        ([true, true], [false, true], false, false, "ccting changed root.py mid.py once"),
        ([false, false], [false, true], false, true, ""),
        ([false, false], [true, true], true, true, ""),
    ] {
        let mut answer = file_answer(Verb::Delete, Outcome::Planned, vec![], None);
        let mut pending = Vec::new();
        for ((path, missed), flag) in ["root.py", "mid.py"].into_iter().zip(missed).zip(flags) {
            let file = FileChange {
                path: path.into(), old_hash: None, old_chars: 0, new_hash: None,
                lines_changed: LinesChanged(None), eol: None,
            };
            let mut step = file_answer(Verb::Delete, Outcome::Written, vec![file], Some(path.into()));
            step.parse_checked = flag;
            if missed {
                step.next = ting_catch_up(&[path.into()]);
            }
            merge_member(&mut answer, step, &mut pending);
        }
        assert_eq!(answer.ting_told, told, "{missed:?}");
        assert_eq!(answer.parse_checked, checked, "{flags:?}");
        assert_eq!(answer.reason.as_deref(), Some("root.py; mid.py"));
        assert_eq!(answer.files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["root.py", "mid.py"]);
        assert_eq!(answer.next.contains("ccting changed"), !expected.is_empty());
        assert!(answer.next.contains(expected), "{missed:?}: {}", answer.next);
    }
}
