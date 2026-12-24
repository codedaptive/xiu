// codechi:test zut
use super::{remove_member, TingReachAnswers};
use crate::answer::Outcome;
use crate::args::{Verb, VerbCall};
use crate::batch_verbs::WriteScope;
use files::{Disk, MemoryDisk};
use std::path::Path;
use ting::{FakeTing, FileHash, Orphan, SymbolAnswer, SymbolPlace};

#[test]
fn remove_member_planned_lines_and_read_refusals() {
    let repo = Path::new("/repo");
    let ting = FakeTing::default();
    let call = VerbCall { verb: Verb::Delete, dry_run: true, args: Default::default() };
    for (case, walls, expected) in [
        ("member text stale", None, Err("item.py: stale hash")),
        ("middle", None, Ok((2, 2))),
        ("invalid utf8", None, Ok((2, 2))),
        ("last", None, Ok((1, 1))),
        ("wall", Some("allowed"), Err("outside the zone walls")),
        ("folder", None, Err("is a folder")),
        ("link", None, Err("outside the repository")),
        ("member text stale past end", None, Err("item.py: stale hash")),
    ] {
        let disk = MemoryDisk::new();
        disk.create_dir_all(repo).unwrap();
        let path = repo.join("item.py");
        let content: &[u8] = match case {
            "middle" => "x = 'é'\ndef member():\n    pass\ny = 2\n".as_bytes(),
            "invalid utf8" => b"x = '\xff'\ndef member():\n    pass\ny = 2\n",
            _ => "x = 'é'\ndef member():\n    pass\n".as_bytes(),
        };
        match case {
            "folder" => disk.create_dir(&path).unwrap(),
            "link" => {
                let outside = Path::new("/other.py");
                disk.write_new(outside, content).unwrap();
                disk.symlink(outside, &path).unwrap();
            }
            _ => disk.write_new(&path, content).unwrap(),
        }
        let start_byte = if case == "invalid utf8" { 8 } else { 9 };
        let place = SymbolPlace {
            id: "member".into(), name: "member".into(), kind: "function".into(), file: "item.py".into(),
            start_line: 2, end_line: 3, start_byte, end_byte: start_byte + 22, hash: files::hash_bytes(content),
        };
        let answers = TingReachAnswers {
            places: std::collections::HashMap::from([(place.id.clone(), place)]).into(), seen: Default::default(),
            repo, ting: &ting,
            members: vec![Orphan {
                id: "member".into(), name: "member".into(), kind: "function".into(),
                file: "item.py".into(), start_line: 2, end_line: if case == "member text stale past end" { 9 } else { 3 },
            }].into(),
            files: vec![FileHash {
                file: "item.py".into(), hash: Some(files::hash_bytes(content)), stale: expected.is_err() && !case.starts_with("member text stale"),
            }].into(),
            unverified: Default::default(), problem: Default::default(),
        };
        let scope = WriteScope { disk: &disk, repo, walls, stop: None };
        let mut planned = std::collections::HashMap::new();
        if case.starts_with("member text stale") {
            planned.insert("item.py".into(), "x = 'é'\ndef member():\n    fail\n".as_bytes().to_vec());
        }
        let result = remove_member(&answers, "member", &call, Some(&mut planned), scope, &ting);
        match expected {
            Ok(lines) => {
                let answer = result.unwrap();
                assert_eq!(answer.outcome, Outcome::Planned, "{case}");
                assert_eq!(answer.files[0].lines_changed, edits::LinesChanged(Some(lines)), "{case}");
            }
            Err(token) => {
                assert!(result.is_err(), "{case}: expected an error");
                let answer = result.unwrap_err();
                assert_eq!(answer.outcome, if case.starts_with("member text stale") { Outcome::Stale } else { Outcome::Refused }, "{case}");
                assert!(answer.reason.as_deref().unwrap().contains(token), "{case}: {:?}", answer.reason);
            }
        }
    }
}

#[test]
fn remove_member_refuses_unknown_or_stale_members() {
    let current = "c0532409e6ee32c4345af58ba65b54b184afa54b389e22f15d26a14defc19ff3";
    for (id, exists, hash, member_name, start_line, end_line, outcome, reason) in [
        ("missing", true, current, "member", 1, 2, Outcome::Refused, "item.py: absent"),
        ("stale", true, current, "member", 1, 2, Outcome::Stale, "item.py: stale hash"),
        ("unknown", true, "wrong", "member", 1, 2, Outcome::Refused, "unknown cascade member: unknown"),
        ("member", false, "wrong", "member", 1, 2, Outcome::Stale, "item.py: stale hash"),
        ("member", true, "wrong", "member", 1, 2, Outcome::Stale, "item.py: stale hash"),
        ("member", true, current, "member", 1, 9, Outcome::Refused, "item.py: lines 1 to 9 are outside the file of 2 lines"),
        ("member", true, current, "other", 1, 2, Outcome::Refused, "item.py: `other` is not on lines 1 to 2"),
        ("member", true, current, "member", 3, 4, Outcome::Refused, "item.py: lines 3 to 4 are outside the file of 2 lines"),
        ("member", true, current, "member", 1, 1, Outcome::Stale, "item.py: stale hash"),
    ] {
        let disk = MemoryDisk::new();
        let repo = Path::new("/repo");
        disk.create_dir_all(repo).unwrap();
        if exists {
            disk.write_new(&repo.join("item.py"), b"def member():\n    pass\n").unwrap();
        }
        let mut ting = FakeTing::default();
        ting.symbols.insert("missing".into(), Ok(SymbolAnswer::NotFound { message: "absent".into() }));
        ting.symbols.insert("stale".into(), Ok(SymbolAnswer::Stale { hash: "new".into() }));
        let place = SymbolPlace {
            id: "member".into(), name: "member".into(), kind: "function".into(), file: "item.py".into(),
            start_line: 1, end_line: 2, start_byte: 0, end_byte: 22, hash: current.into(),
        };
        let answers = TingReachAnswers {
            places: std::collections::HashMap::from([(place.id.clone(), place)]).into(), seen: Default::default(),
            repo, ting: &ting,
            members: vec![Orphan {
                id: if id == "unknown" { "member" } else { id }.into(), name: member_name.into(), kind: "function".into(),
                file: "item.py".into(), start_line, end_line,
            }].into(),
            files: vec![FileHash { file: "item.py".into(), hash: Some(hash.into()), stale: false }].into(),
            unverified: Default::default(), problem: Default::default(),
        };
        let call = VerbCall { verb: Verb::Delete, dry_run: false, args: Default::default() };
        let scope = WriteScope { disk: &disk, repo, walls: None, stop: None };
        let answer = remove_member(&answers, id, &call, None, scope, &ting).unwrap_err();
        assert_eq!(answer.outcome, outcome, "{id} exists={exists} name={member_name} end={end_line}");
        assert_eq!(answer.reason.as_deref(), Some(reason), "{id} exists={exists} name={member_name} end={end_line}");
        assert!(answer.files.is_empty(), "{id} exists={exists} name={member_name} end={end_line}");
    }
}
