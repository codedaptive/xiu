// codechi:test zut
use crate::answer::{not_indexed_answer, Outcome, RefusalKind};
use crate::args::Verb;
use crate::exit::{exit_code_for, ExitCode};

#[test]
fn not_indexed_answer_reports_unavailable_and_edit_file() {
    let answer = not_indexed_answer(Verb::Delete, "lib.pyi");
    assert_eq!(answer.outcome, Outcome::Unavailable);
    assert_eq!(exit_code_for(answer.outcome), ExitCode::Unavailable);
    assert_eq!(answer.kind, Some(RefusalKind::NotIndexed));
    assert_eq!(answer.reason.as_deref(), Some("lib.pyi is not in Ting's index"));
    assert_eq!(answer.next, "change lib.pyi with edit-file, which needs no symbol answer");
    assert!(answer.files.is_empty());
}
