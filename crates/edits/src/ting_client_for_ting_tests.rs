// codechi:test zut
use crate::TingClient;
use std::path::Path;
use ting::{ChangedAnswer, FakeTing, ParseCheckAnswer, Part, TingError};

#[test]
fn forwards_each_method_to_ting() {
    let repo = Path::new("/repo");
    let failed = TingError::Failed { code: Some(1), stderr: "no index".into() };
    let unsupported = ParseCheckAnswer::Unsupported { reason: "no parser".into() };
    let ting = FakeTing {
        symbols: [("known".into(), Err(failed.clone()))].into(),
        parse_checks: [(b"bad".to_vec(), Ok(unsupported.clone()))].into(),
        parse: Some(Ok(ParseCheckAnswer::Errors(vec![]))),
        ..Default::default()
    };
    let down = FakeTing { unavailable: true, ..Default::default() };

    assert!(TingClient::answers(&ting, Part::A));
    assert!(!TingClient::answers(&down, Part::A));

    assert_eq!(TingClient::symbol(&ting, repo, "known"), Err(failed));
    assert_eq!(TingClient::symbol(&ting, repo, "missing"), Err(TingError::NotAvailable));

    assert_eq!(TingClient::parse_check(&ting, repo, "a.rs", b"bad"), Ok(unsupported));
    assert_eq!(TingClient::parse_check(&ting, repo, "a.rs", b"good"), Ok(ParseCheckAnswer::Errors(vec![])));

    let answer = TingClient::changed(&ting, repo, &["a.rs", "b.rs"]);
    assert_eq!(answer, Ok(ChangedAnswer { accepted: vec!["a.rs".into(), "b.rs".into()], refused: vec![] }));
    assert_eq!(*ting.changed.borrow(), vec![vec!["a.rs".to_string(), "b.rs".to_string()]]);
}
