// codechi:test zut
use crate::plan_draft::PlanDraft;
use crate::plan_skeleton::plan_skeleton;
use crate::{BaseHash, FileEntry, FileRefusal, LinesChanged, Outcome, PlannedWrite, RefusalCause};
use files::Eol;
use std::path::Path;
use ting::{FakeTing, ParseCheckAnswer};

#[test]
fn guards_then_drafts_then_checks_and_assembles() {
    let bad = FakeTing { parse: Some(Ok(ParseCheckAnswer::Errors(vec![]))), ..Default::default() };
    let skipped = FakeTing { unavailable: true, ..Default::default() };
    let stale = FileRefusal::caused(
        RefusalCause::StaleHash,
        Outcome::Stale,
        "The file does not exist, so it no longer has the base_hash old that was given.",
    );
    let missing = || FileRefusal::caused(RefusalCause::FileMissing, Outcome::Refused, "missing");
    let good = PlannedWrite {
        entry: FileEntry {
            path: "a.rs".into(),
            old_hash: Some("b95becd154aa095f76c4ca47a5aeb8350d6dfcb838404edfc9dae06628de938d".into()),
            new_hash: Some("c865f6c5ab8d1b0bcd383a5e1e3879d22681c96bf462c269b7581d523fbe70ab".into()),
            lines_changed: LinesChanged(Some((1, 1))),
            eol: Eol::Lf,
        },
        bytes: b"z\n".to_vec(),
        old_chars: 6,
        create: true,
        note: Some("the parse check was not run: Code Chi Ting does not answer part A".into()),
    };
    let rows = [
        ("guard", Some(BaseHash::Hash("old".into())), None, &bad, false, Err(stale)),
        ("draft", None, None, &bad, true, Err(missing())),
        ("parse", None, None, &bad, false,
         Err(FileRefusal::caused(RefusalCause::ParseError, Outcome::Refused, "a.rs would not parse"))),
        ("entry", None, Some("héllo\n".as_bytes()), &skipped, false, Ok(good)),
    ];
    for (name, base, current, ting, refuse, want) in rows {
        let got = plan_skeleton(ting, Path::new("/repo"), "a.rs", base.as_ref(), current, |_| {
            assert!(base.is_none(), "{name}: draft ran after stale guard");
            if refuse {
                return Err(missing());
            }
            Ok(PlanDraft {
                new_text: "z\n".into(),
                lines_changed: LinesChanged(Some((1, 1))),
                eol: Eol::Lf,
                create: true,
            })
        });
        assert_eq!(got, want, "{name}");
    }
}
