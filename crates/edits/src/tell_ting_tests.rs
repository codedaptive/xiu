// codechi:test rit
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
    let a: &[&str] = &["src/a.rs"];
    let a_b: &[&str] = &["src/a.rs", "src/b.rs"];
    let a_rs = vec![vec!["src/a.rs".to_string()]];
    let a_b_rs = vec![vec!["src/a.rs".to_string(), "src/b.rs".to_string()]];
    let rows = [
        ("told", a, true, Ok(ChangedAnswer { accepted: vec!["src/a.rs".to_string()], refused: Vec::new() }),
         None, a_rs.clone()),
        ("no part A", a, false, Ok(ChangedAnswer { accepted: Vec::new(), refused: Vec::new() }),
         Some("Code Chi Ting was not told of the change: Code Chi Ting does not answer part A"), Vec::new()),
        ("not available", a, true, Err(TingError::NotAvailable),
         Some("Code Chi Ting was not told of the change: Code Chi Ting is not available"), a_rs.clone()),
        ("failed", a, true, Err(TingError::Failed { code: Some(1), stderr: "no index\n".to_string() }),
         Some("Code Chi Ting was not told of the change: ccting failed (exit 1): no index"), a_rs.clone()),
        ("unreadable", a, true, Err(TingError::Unreadable { detail: "not JSON".to_string() }),
         Some("Code Chi Ting was not told of the change: ccting's answer could not be read: not JSON"), a_rs.clone()),
        ("outside the repo", a, true, Err(TingError::OutsideRepo { index: "/up".to_string() }),
         Some("Code Chi Ting was not told of the change: ccting answered from the index at /up, not this repository's; refused"),
         a_rs.clone()),
        ("refused one", a, true, refused(&[("src/a.rs", "outside the index")]),
         Some("Code Chi Ting was not told of the change: Ting refused src/a.rs: outside the index"), a_rs.clone()),
        ("refused two", a, true, refused(&[("src/a.rs", "outside the index"), ("src/b.rs", "ignored")]),
         Some("Code Chi Ting was not told of the change: Ting refused src/a.rs: outside the index; Ting refused src/b.rs: ignored"),
         a_rs.clone()),
        ("two paths taken", a_b, true,
         Ok(ChangedAnswer { accepted: vec!["src/a.rs".to_string(), "src/b.rs".to_string()], refused: Vec::new() }),
         None, a_b_rs.clone()),
        ("one of two refused", a_b, true, refused(&[("src/b.rs", "ignored")]),
         Some("Code Chi Ting was not told of the change: Ting refused src/b.rs: ignored"), a_b_rs.clone()),
        ("empty list", &[], false, Ok(ChangedAnswer { accepted: Vec::new(), refused: Vec::new() }), None, Vec::new()),
    ];
    for (name, paths, answers_a, changed, want, calls) in rows {
        let mut ting = FakeTing::parses();
        ting.answers_a = answers_a;
        ting.changed = changed;
        assert_eq!(tell_ting(&ting, Path::new("/repo"), paths).as_deref(), want, "{name}");
        assert_eq!(*ting.calls.borrow(), calls, "{name}");
    }
}
