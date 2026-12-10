use crate::fake_ting::FakeTing;
use crate::tell_ting::tell_ting;
use std::path::Path;
use ting::{ChangedAnswer, RefusedPath, TingError};

fn refused(paths: &[(&str, &str)]) -> Result<ChangedAnswer, TingError> {
    Ok(ChangedAnswer {
        accepted: Vec::new(),
        refused: paths
            .iter()
            .map(|(path, reason)| RefusedPath { path: path.to_string(), reason: reason.to_string() })
            .collect(),
    })
}

#[test]
fn tell_ting_notes_every_way_ting_was_not_told() {
    let a_rs = vec![vec!["src/a.rs".to_string()]];
    let rows = [
        ("told", true, Ok(ChangedAnswer { accepted: vec!["src/a.rs".to_string()], refused: Vec::new() }),
         None, a_rs.clone()),
        ("no part A", false, Ok(ChangedAnswer { accepted: Vec::new(), refused: Vec::new() }),
         Some("Code Chi Ting was not told of the change: Code Chi Ting does not answer part A"), Vec::new()),
        ("not available", true, Err(TingError::NotAvailable),
         Some("Code Chi Ting was not told of the change: Code Chi Ting is not available"), a_rs.clone()),
        ("failed", true, Err(TingError::Failed { code: Some(1), stderr: "no index\n".to_string() }),
         Some("Code Chi Ting was not told of the change: ccting failed (exit 1): no index"), a_rs.clone()),
        ("unreadable", true, Err(TingError::Unreadable { detail: "not JSON".to_string() }),
         Some("Code Chi Ting was not told of the change: ccting's answer could not be read: not JSON"), a_rs.clone()),
        ("outside the repo", true, Err(TingError::OutsideRepo { index: "/up".to_string() }),
         Some("Code Chi Ting was not told of the change: ccting answered from the index at /up, not this repository's; refused"),
         a_rs.clone()),
        ("refused one", true, refused(&[("src/a.rs", "outside the index")]),
         Some("Code Chi Ting was not told of the change: Ting refused src/a.rs: outside the index"), a_rs.clone()),
        ("refused two", true, refused(&[("src/a.rs", "outside the index"), ("src/b.rs", "ignored")]),
         Some("Code Chi Ting was not told of the change: Ting refused src/a.rs: outside the index; Ting refused src/b.rs: ignored"),
         a_rs.clone()),
    ];
    for (name, answers_a, changed, want, calls) in rows {
        let mut ting = FakeTing::parses();
        ting.answers_a = answers_a;
        ting.changed = changed;
        assert_eq!(tell_ting(&ting, Path::new("/repo"), "src/a.rs").as_deref(), want, "{name}");
        assert_eq!(*ting.calls.borrow(), calls, "{name}");
    }
}
