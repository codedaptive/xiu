// codechi:test zut
use super::move_ting_answers_tests::refs;
use super::{swift_move_evidence, MoveAnswers, MoveFiles};
use crate::answer::{Answer, Outcome};
use files::MemoryDisk;
use std::path::Path;
use ting::{Completeness, CompletenessReason, FakeTing, FileHash, FileSymbol, Lookup, PlaceKind, ReasonKind,
    ReferencePlace, ReferencesAnswer, SymbolAnswer, SymbolPlace};

const WORK: &str = "func f(_ b: B) { b.secret; b.tag }\n";

fn member(id: &str) -> FileSymbol {
    FileSymbol {
        id: id.into(), name: id.rsplit("::").next().unwrap().into(), kind: "property".into(),
        start_line: 1, end_line: 1, start_byte: 0, end_byte: 34,
    }
}

fn place(id: &str) -> SymbolPlace {
    let symbol = member(id);
    SymbolPlace {
        id: symbol.id, name: symbol.name, kind: symbol.kind, file: id.split("::").next().unwrap().into(),
        start_line: 1, end_line: 1, start_byte: 0, end_byte: 34, hash: "old".into(),
    }
}

fn answer(id: &str) -> ReferencesAnswer {
    ReferencesAnswer {
        id: id.into(),
        places: vec![ReferencePlace {
            file: "Work.swift".into(), line: 1, col: 19, end_col: 25, kind: PlaceKind::Use, verified: true,
        }],
        ..refs()
    }
}

fn fake() -> FakeTing {
    let mut ting = FakeTing::default();
    let named = ["Work.swift::f", "Work.swift::A::secret", "Other.swift::E::secret"].map(place);
    ting.symbols.insert("secret".into(), Ok(SymbolAnswer::Ambiguous(named.into())));
    for id in ["Other.swift::E::secret", "Tools.swift::U::tag", "Work.swift::A::secret", "Work.swift::T::tag"] {
        ting.references.insert(id.into(), Ok(Lookup::Answered(answer(id))));
    }
    ting
}

fn gather(ting: &FakeTing, text: &str, extra: &[&str]) -> Result<Vec<ReferencesAnswer>, Box<Answer>> {
    let disk = MemoryDisk::new();
    let files = MoveFiles {
        disk: &disk, repo: Path::new("/"), walls: None,
        contents: [("Work.swift".into(), text.into())].into(),
        folder_has_init: false, siblings_have_init: false, init_path: String::new(),
    };
    let mut source = place("Work.swift::f");
    source.end_line = text.lines().count().try_into().unwrap();
    let in_source = ["Work.swift::f", "Work.swift::A::secret", "Work.swift::T::tag", "Work.swift::unused"];
    let a = MoveAnswers {
        source: &source, target: "Tools.swift", language: "swift",
        importers: Default::default(), modules: Default::default(), imports: Default::default(),
        symbols: [
            ("Work.swift".into(), in_source.into_iter().chain(extra.iter().copied()).map(member).collect()),
            ("Tools.swift".into(), ["Tools.swift::U::tag"].map(member).into()),
        ].into(),
    };
    swift_move_evidence(&files, &a, ting)
}

#[test]
fn swift_move_evidence_collects_each_candidate_once() {
    let sec = "Work.swift::A2::sec";
    for (case, text, supply_sec, expected) in [
        ("substring", "func f(_ b: B) {\n b.secret\n b.tag\n}\n", false,
            vec!["Other.swift::E::secret", "Tools.swift::U::tag", "Work.swift::A::secret", "Work.swift::T::tag"]),
        ("range endpoint", "func f(_ b: B) {\n b.secret\n b.tag\n for _ in 1...sec {}\n}\n", true,
            vec!["Other.swift::E::sec", "Other.swift::E::secret", "Tools.swift::U::tag", "Work.swift::A2::sec",
                "Work.swift::A::secret", "Work.swift::T::tag"]),
    ] {
        let mut ting = fake();
        if supply_sec {
            let secs = [sec, "Other.swift::E::sec"];
            ting.symbols.insert("sec".into(), Ok(SymbolAnswer::Ambiguous(secs.map(place).into())));
            for id in secs {
                ting.references.insert(id.into(), Ok(Lookup::Answered(answer(id))));
            }
        }
        let result = gather(&ting, text, &[sec]);
        assert!(result.is_ok(), "{case}: {result:?}");
        let ids: Vec<_> = result.unwrap().into_iter().map(|refs| refs.id).collect();
        assert_eq!(ids, expected, "{case}");
    }
}

#[test]
fn swift_move_evidence_keeps_conflicting_uses_and_limits_verified_definitions() {
    let binding = |id: &str| {
        let mut reply = answer(id);
        reply.places.push(ReferencePlace {
            file: place(id).file, line: 1, col: 15, end_col: 21, kind: PlaceKind::Definition, verified: true,
        });
        Lookup::Answered(reply)
    };
    let secret = "Work.swift::A::secret";
    let external = "Other.swift::E::secret";
    let tag = "Work.swift::T::tag";
    let target = "Tools.swift::U::tag";
    for (case, lookup, expected) in [
        ("absent target", binding(target), vec![secret, tag]),
        ("missing", Lookup::NotFound { message: "gone".into() }, vec![secret]),
        ("ambiguous", Lookup::Ambiguous(vec![place(tag), place(target)]), vec![secret]),
        ("wrong id", binding("Work.swift::X::tag"), vec![secret]),
    ] {
        let mut ting = fake();
        for id in [secret, external, tag] { ting.references.insert(id.into(), Ok(binding(id))); }
        ting.references.insert(target.into(), Ok(lookup));
        let answers = gather(&ting, WORK, &[]).unwrap();
        let verified: Vec<_> = answers.iter().filter(|r| r.places.iter()
            .any(|p| p.kind == PlaceKind::Definition && p.verified)).map(|r| r.id.as_str()).collect();
        assert_eq!(verified, expected, "{case}");
        let other = answers.iter().find(|r| r.id == external).unwrap();
        assert!(other.places.iter().any(|p| p.kind == PlaceKind::Use && p.verified), "{case}");
    }
}

#[test]
fn swift_move_evidence_checks_freshness_and_completeness() {
    let current = files::hash_bytes(WORK.as_bytes());
    for (name, file, reason, expected) in [
        ("current hash", Some((current.as_str(), false)), None, Ok(true)),
        ("changed hash", Some(("old", false)), None, Err(Outcome::Stale)),
        ("stale file", Some((current.as_str(), true)), None, Err(Outcome::Stale)),
        ("name only", None, Some(ReasonKind::NameOnly), Ok(true)),
        ("unresolved", None, Some(ReasonKind::Unresolved), Ok(false)),
    ] {
        let mut ting = fake();
        let mut reply = answer("Work.swift::A::secret");
        reply.files = file.into_iter()
            .map(|(hash, stale)| FileHash { file: "Work.swift".into(), hash: Some(hash.into()), stale })
            .collect();
        if let Some(kind) = reason {
            let reasons = vec![CompletenessReason { kind, detail: "site".into() }];
            reply.completeness = Completeness { complete: false, reasons };
        }
        ting.references.insert(reply.id.clone(), Ok(Lookup::Answered(reply)));
        let verified = gather(&ting, WORK, &[])
            .map(|all| all.iter().find(|r| r.id == "Work.swift::A::secret").unwrap().places[0].verified)
            .map_err(|error| error.outcome);
        assert_eq!(verified, expected, "{name}");
    }
    let mut ting = fake();
    ting.symbols.insert("secret".into(), Ok(SymbolAnswer::Stale { hash: "new".into() }));
    assert_eq!(gather(&ting, WORK, &[]).map_err(|error| error.outcome), Err(Outcome::Stale));
}
