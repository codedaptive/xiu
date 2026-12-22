// codechi:test zit
use std::time::{SystemTime, UNIX_EPOCH};
use ting::{answers, Part};

#[test]
fn empty_path_makes_ting_unavailable() {
    let directory = std::env::temp_dir().join(format!(
        "ting-availability-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir(&directory).unwrap();
    std::env::set_var("PATH", &directory);
    std::env::set_var("PATHEXT", ".EXE");

    let results = [Part::A, Part::B, Part::C].map(|part| (part, answers(part)));
    std::fs::remove_dir(&directory).unwrap();

    for (part, answered) in results {
        assert!(!answered, "Ting must not answer part {part:?} on an empty PATH");
    }
}
