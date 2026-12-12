use super::{answer_tests::Answer, row_tests::Row};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;

const WALLS: Answer = Answer::RefusedPrefix("outside the zone walls: ");

pub(super) fn rows() -> Vec<Row> {
    use Answer::*;
    vec![
        Row { name: "plain file inside walls", setup: |root, _| { fs::write(root.join("in/plain"), b"old").unwrap(); }, path: "in/plain", absolute: true, walls: Some("in"), answers: [Ok, Exists(" already exists"), Ok] },
        Row { name: "new file inside walls", setup: |_, _| {}, path: "in/new", absolute: false, walls: Some("in"), answers: [Ok, Ok, Missing] },
        #[cfg(unix)]
        Row { name: "link inside root", setup: |root, _| { fs::write(root.join("in/target"), b"old").unwrap(); symlink(root.join("in/target"), root.join("in/link")).unwrap(); }, path: "in/link", absolute: false, walls: None, answers: [Ok, Exists(" already exists"), Ok] },
        #[cfg(unix)]
        Row { name: "link outside root", setup: |root, outside| { fs::write(outside.join("target"), b"old").unwrap(); symlink(outside.join("target"), root.join("in/link")).unwrap(); }, path: "in/link", absolute: false, walls: None, answers: [LeadsOut("outside the repository root: in/link"), Exists(" already exists"), Ok] },
        #[cfg(unix)]
        Row { name: "link target outside walls", setup: |root, _| { fs::write(root.join("out/target"), b"old").unwrap(); symlink(root.join("out/target"), root.join("in/link")).unwrap(); }, path: "in/link", absolute: false, walls: Some("in"), answers: [WALLS, Exists(" already exists"), Ok] },
        #[cfg(unix)]
        Row { name: "link outside walls", setup: |root, _| { fs::write(root.join("in/target"), b"old").unwrap(); symlink(root.join("in/target"), root.join("out/link")).unwrap(); }, path: "out/link", absolute: false, walls: Some("in"), answers: [WALLS, WALLS, WALLS] },
        #[cfg(unix)]
        Row { name: "folder link out of walls", setup: |root, _| { symlink(root.join("out"), root.join("in/dir")).unwrap(); }, path: "in/dir/new", absolute: false, walls: Some("in"), answers: [WALLS, WALLS, WALLS] },
        #[cfg(unix)]
        Row { name: "dangling folder link", setup: |root, _| { symlink(root.join("in/nowhere"), root.join("in/gone")).unwrap(); }, path: "in/gone/new", absolute: false, walls: None, answers: [RefusedExact("is under a dangling symlink: in/gone"); 3] },
        #[cfg(unix)]
        Row { name: "parent link loop", setup: |root, _| { symlink(root.join("in/b"), root.join("in/a")).unwrap(); symlink(root.join("in/a"), root.join("in/b")).unwrap(); }, path: "in/a/new", absolute: false, walls: None, answers: [RefusedExact("is under a dangling symlink: in/a"); 3] },
        #[cfg(unix)]
        Row { name: "dangling link under folder alias", setup: |root, _| { fs::create_dir(root.join("d")).unwrap(); symlink(root.join("d/missing"), root.join("d/gone")).unwrap(); symlink(root.join("d"), root.join("a")).unwrap(); }, path: "a/gone/x.txt", absolute: false, walls: None, answers: [RefusedExact("is under a dangling symlink: a/gone"); 3] },
        #[cfg(unix)]
        Row { name: "outward link then dangling beyond", setup: |root, outside| { symlink(outside, root.join("in/away")).unwrap(); symlink(outside.join("nowhere"), outside.join("gone")).unwrap(); }, path: "in/away/gone/x.txt", absolute: false, walls: None, answers: [LeadsOut("outside the repository root: in/away/gone/x.txt"); 3] },
        #[cfg(unix)]
        Row { name: "dangling link text leads out", setup: |root, outside| { symlink(outside.join("nowhere"), root.join("in/gone")).unwrap(); }, path: "in/gone/new", absolute: false, walls: None, answers: [LeadsOut("outside the repository root: in/gone/new"); 3] },
        Row { name: "path outside walls", setup: |_, _| {}, path: "out/new", absolute: false, walls: Some("in"), answers: [WALLS, WALLS, WALLS] },
        #[cfg(unix)]
        Row { name: "parent outside root", setup: |root, outside| { symlink(outside, root.join("sub")).unwrap(); }, path: "sub/new", absolute: false, walls: None, answers: [LeadsOut("outside the repository root: sub/new"), LeadsOut("outside the repository root: sub/new"), LeadsOut("outside the repository root: sub/new")] },
        #[cfg(unix)]
        Row { name: "dangling final link", setup: |root, _| { symlink(root.join("in/missing"), root.join("in/link")).unwrap(); }, path: "in/link", absolute: false, walls: None, answers: [RefusedExact("is a dangling symlink"), Exists(" already exists"), Ok] },
        #[cfg(unix)]
        Row { name: "final link loop", setup: |root, _| { symlink(root.join("in/link2"), root.join("in/link")).unwrap(); symlink(root.join("in/link"), root.join("in/link2")).unwrap(); }, path: "in/link", absolute: false, walls: None, answers: [RefusedExact("is a dangling symlink"), Exists(" already exists"), Ok] },
        #[cfg(unix)]
        Row { name: "dangling final link leads out", setup: |root, outside| { symlink(outside.join("missing"), root.join("in/link")).unwrap(); }, path: "in/link", absolute: false, walls: None, answers: [LeadsOut("outside the repository root: in/link"), Exists(" already exists"), Ok] },
        Row { name: "missing path without walls", setup: |_, _| {}, path: "in/missing", absolute: false, walls: None, answers: [Ok, Ok, Missing] },
        Row { name: "missing parent", setup: |_, _| {}, path: "in/a/b/new", absolute: false, walls: Some("in"), answers: [Ok, Ok, Missing] },
        Row { name: "missing parent above the walls", setup: |_, _| {}, path: "in/x/y/a/new", absolute: false, walls: Some("in/x/y"), answers: [RefusedExact("outside the zone walls: in/x"), RefusedExact("outside the zone walls: in/x"), Missing] },
        #[cfg(unix)]
        Row { name: "missing parent under link out of walls", setup: |root, _| { symlink(root.join("out"), root.join("in/dir")).unwrap(); }, path: "in/dir/a/new", absolute: false, walls: Some("in"), answers: [WALLS, WALLS, WALLS] },
        #[cfg(unix)]
        Row { name: "missing parent under link out of root", setup: |root, outside| { symlink(outside, root.join("in/ext")).unwrap(); }, path: "in/ext/a/new", absolute: false, walls: None, answers: [LeadsOut("outside the repository root: in/ext/a/new"); 3] },
        Row { name: "folder at path", setup: |root, _| { fs::create_dir(root.join("in/dir")).unwrap(); }, path: "in/dir", absolute: false, walls: Some("in"), answers: [RefusedExact("is a folder"), Exists(" already exists as a folder"), RefusedExact("is a folder")] },
        #[cfg(unix)]
        Row { name: "link to a folder", setup: |root, _| { fs::create_dir(root.join("in/real")).unwrap(); symlink(root.join("in/real"), root.join("in/link")).unwrap(); }, path: "in/link", absolute: false, walls: Some("in"), answers: [RefusedExact("is a folder"), Exists(" already exists"), Ok] },
        Row { name: "parent is a file", setup: |root, _| { fs::write(root.join("in/plain"), b"old").unwrap(); }, path: "in/plain/new", absolute: false, walls: Some("in"), answers: [RefusedExact("is under a file, not a folder"); 3] },
        Row { name: "climb through a file", setup: |root, _| { fs::write(root.join("in/plain"), b"old").unwrap(); }, path: "in/plain/../new", absolute: false, walls: Some("in"), answers: [RefusedExact("climbs out of its folder with \"..\""); 3] },
        Row { name: "missing parent under a file", setup: |root, _| { fs::write(root.join("in/plain"), b"old").unwrap(); }, path: "in/plain/a/new", absolute: false, walls: Some("in"), answers: [RefusedExact("is under a file, not a folder"); 3] },
    ]
}

