// codechi:test zit
// Zone integration test: a real PATH holding one empty directory makes Ting unavailable for every part.
// This exercises the real environment and filesystem without a ccting executable.
use std::time::{SystemTime, UNIX_EPOCH};
use ting::{answers, is_available, Part};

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

    let available = is_available();
    let results = [Part::A, Part::B, Part::C].map(|part| (part, answers(part)));
    std::fs::remove_dir(&directory).unwrap();

    assert!(!available, "Ting must be unavailable on an empty PATH");
    for (part, answered) in results {
        assert!(!answered, "Ting must not answer part {part:?} on an empty PATH");
    }
}
