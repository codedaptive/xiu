// codechi:test rit
mod support;

use edits::{plan_symbol_edit, LinesChanged};
use std::io::ErrorKind;
use std::process::Command;
use ting::SymbolAnswer;

const ORIGINAL: &str = "// café\r\n\r\npub fn chosen() -> i32 {\r\n    1\r\n}\r\npub fn untouched() {}\r\n";
const SOURCE: &str = "pub fn chosen() -> i32 {\r\n    1\r\n}";
const REPLACEMENT: &str = "pub fn chosen() -> i32 {\r\n    2\r\n}";
const EXPECTED: &str = "// café\r\n\r\npub fn chosen() -> i32 {\r\n    2\r\n}\r\npub fn untouched() {}\r\n";

#[test]
fn ting_symbol_disk_offsets_join_edits_plan_symbol_edit_on_crlf() {
    support::with_ccting_state(
        "ting_symbol_disk_offsets_join_edits_plan_symbol_edit_on_crlf",
        || {
            match Command::new("ccting").arg("--version").output() {
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    panic!("ccting is required; CRLF symbol offsets were not checked");
                }
                result => {
                    let output = result.expect("could not execute ccting --version");
                    assert!(output.status.success(), "ccting --version failed: {output:?}");
                }
            }

            support::with_repo(ORIGINAL.as_bytes(), |repo| {
                let disk = std::fs::read(repo.join("src/lib.rs")).unwrap();
                assert_eq!(disk, ORIGINAL.as_bytes(), "the fixture must contain literal CRLF bytes");
                let answer = ting::symbol(repo, "chosen").expect("Ting A1 symbol failed");
                let SymbolAnswer::Found(found) = answer else { panic!("expected chosen, got {answer:?}") };
                assert_eq!(found.place.file, "src/lib.rs");
                assert_eq!(found.place.name, "chosen");
                assert_eq!((found.place.start_line, found.place.end_line), (3, 5));
                assert_eq!((found.place.start_byte, found.place.end_byte), (12, 46));
                assert_eq!(found.source.as_bytes(), SOURCE.as_bytes());
                assert_eq!(&disk[12..46], SOURCE.as_bytes());

                let plan = plan_symbol_edit(
                    std::str::from_utf8(&disk).unwrap(),
                    usize::try_from(found.place.start_line).unwrap(),
                    usize::try_from(found.place.start_byte).unwrap(),
                    usize::try_from(found.place.end_byte).unwrap(),
                    &found.source,
                    REPLACEMENT,
                )
                .expect("the unchanged on-disk span must be accepted by the edits planner");
                assert_eq!(plan.new_text.as_bytes(), EXPECTED.as_bytes());
                assert_eq!(plan.lines_changed, LinesChanged(Some((3, 5))));
                assert_eq!(std::fs::read(repo.join("src/lib.rs")).unwrap(), ORIGINAL.as_bytes(), "planning writes nothing");
            });
        },
    );
}
