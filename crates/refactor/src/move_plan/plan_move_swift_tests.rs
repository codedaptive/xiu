use super::plan_move_go_tests::check_existing_move;
use crate::MoveWrite;
use ting::ImportLine;

#[test]
fn plan_move_swift_rows() {
    let old = ("core/Work.swift", Some("Core"), "func keep() {}\npublic func f() {}\n");
    let new = ("lib/Tools.swift", Some("Utilities"), "public func other() {}\n");
    let client = ("app/Use.swift", Some("Client"), "@testable import func Core.f\nfunc call() { f() }\n");
    let import = ImportLine {
        line: 1, text: "@testable import func Core.f".into(), names: vec!["f".into()], from: Some("Core".into()),
    };
    let outside = ("Outside.swift", None, "func other() {}\n");
    for (target, caller, expected) in [
        (new, Some((client, import)), Ok(vec![
            MoveWrite { path: "app/Use.swift".into(),
                text: "@testable import func Utilities.f\nfunc call() { f() }\n".into() },
            MoveWrite { path: "core/Work.swift".into(), text: "func keep() {}\n".into() },
            MoveWrite { path: "lib/Tools.swift".into(), text: "public func other() {}\n\npublic func f() {}\n".into() },
        ])),
        (outside, None, Err("Outside.swift: no module path")),
    ] {
        check_existing_move("swift", "f", old, target, caller, expected);
    }
}
