// codechi:test zit
use super::stale;
use crate::answer::Outcome;

#[test]
fn stale_names_the_file() {
    let answer = stale("src/lib.rs");
    assert_eq!(answer.outcome, Outcome::Stale);
    assert!(answer.reason.unwrap().contains("src/lib.rs"));
}
