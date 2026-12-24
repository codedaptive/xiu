// codechi:test zut
use crate::delete::{decide_delete, Caller, CallerKind, Decision, Reachability};

fn caller(id: &str, file: &str, line: u32, kind: CallerKind) -> Caller {
    Caller { id: id.to_string(), file: file.to_string(), line, kind }
}

fn answer(reached: bool, by: Vec<Caller>, from_outside: bool) -> Reachability {
    Reachability { reached, by, from_outside }
}

#[test]
fn decide_delete_rows() {
    let rows: Vec<(&str, Reachability, bool, bool, &[&str])> = vec![
        ("Swift caller", answer(true, vec![caller("App.run", "Sources/App/Get.swift", 12, CallerKind::Call)], false), false, false, &["still reached by", "App.run", "Sources/App/Get.swift:12"]),
        ("TypeScript caller", answer(true, vec![caller("app.run", "src/get.ts", 7, CallerKind::Reference)], false), false, false, &["still reached by", "app.run", "src/get.ts:7"]),
        ("Go caller", answer(true, vec![caller("pkg.Run", "pkg/get.go", 9, CallerKind::Call)], false), false, false, &["still reached by", "pkg.Run", "pkg/get.go:9"]),
        (
            "from_outside refuses even with test callers allowed",
            answer(true, vec![caller("t::a", "tests/a.rs", 3, CallerKind::Test)], true),
            true,
            false,
            &["outside"],
        ),
        ("reached with no caller named", answer(true, vec![], false), true, false, &["reached", "no caller"]),
        (
            "not reached yet a caller listed",
            answer(false, vec![caller("t::x", "tests/x.rs", 4, CallerKind::Test)], false),
            true,
            false,
            &["not reached", "t::x", "tests/x.rs:4"],
        ),
        ("not reached", answer(false, vec![], false), false, true, &[]),
        (
            "reached by a call",
            answer(true, vec![caller("app::run", "src/a.rs", 12, CallerKind::Call)], false),
            true,
            false,
            &["still reached by", "app::run", "src/a.rs:12"],
        ),
        (
            "reached by a reference",
            answer(true, vec![caller("app::table", "src/b.rs", 7, CallerKind::Reference)], false),
            false,
            false,
            &["still reached by", "app::table", "src/b.rs:7"],
        ),
        (
            "test caller listed before a call: the call is named",
            answer(
                true,
                vec![
                    caller("t::one", "tests/one.rs", 2, CallerKind::Test),
                    caller("app::main", "src/main.rs", 30, CallerKind::Call),
                ],
                false,
            ),
            true,
            false,
            &["still reached by", "app::main", "src/main.rs:30"],
        ),
        (
            "only tests, not allowed",
            answer(true, vec![caller("t::two", "tests/two.rs", 9, CallerKind::Test)], false),
            false,
            false,
            &["only tests", "t::two", "tests/two.rs:9", "allow_test_callers"],
        ),
        (
            "only tests, allowed",
            answer(true, vec![caller("t::two", "tests/two.rs", 9, CallerKind::Test)], false),
            true,
            true,
            &[],
        ),
    ];
    for (row, input, allow, allowed, tokens) in rows {
        match decide_delete(&input, allow) {
            Decision::Allowed => assert!(allowed, "{row}: allowed, expected refused"),
            Decision::Refused(sentence) => {
                assert!(!allowed, "{row}: refused ({sentence}), expected allowed");
                for token in tokens {
                    assert!(sentence.contains(token), "{row}: sentence {sentence:?} lacks {token:?}");
                }
            }
        }
    }
}
