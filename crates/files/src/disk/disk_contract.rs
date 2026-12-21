use super::{Disk, EntryKind};
use std::ffi::OsString;
use std::io::ErrorKind;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

type Row = (&'static str, bool, fn(&dyn Disk, &Path));

fn contract_rows() -> Vec<Row> {
    vec![
        ("read", false, read),
        ("read_link_target", true, read_link_target),
        ("write_new", false, write_new),
        ("write_new_links", true, write_new_links),
        ("symlink_metadata", false, symlink_metadata),
        ("symlink_metadata_links", true, symlink_metadata_links),
        ("metadata_links", true, metadata_links),
        ("read_link", true, read_link),
        ("canonicalize", false, canonicalize),
        ("canonicalize_links", true, canonicalize_links),
        ("canonicalize_no_search", true, canonicalize_no_search),
        ("read_dir", false, read_dir),
        ("read_dir_link", true, read_dir_link),
        ("create_dir", false, create_dir),
        ("create_dir_links", true, create_dir_links),
        ("create_dir_all", false, create_dir_all),
        ("remove_dir", false, remove_dir),
        ("remove_file", false, remove_file),
        ("remove_file_link", true, remove_file_link),
        ("rename", false, rename),
        ("rename_folder", false, rename_folder),
        ("rename_onto_folder", false, rename_onto_folder),
        ("rename_link", true, rename_link),
        ("hard_link", false, hard_link),
        ("hard_link_dangling", true, hard_link_dangling),
        ("symlink", true, symlink),
        ("set_mode", true, set_mode),
    ]
}

pub(crate) fn run_contract(disk: &dyn Disk, root: &Path, skip_unix: bool) {
    let mut failures = Vec::new();
    for (name, unix_only, row) in contract_rows() {
        if skip_unix && unix_only {
            continue;
        }
        let result = catch_unwind(AssertUnwindSafe(|| {
            let folder = root.join(name);
            disk.create_dir(&folder).unwrap();
            row(disk, &folder);
        }));
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "disk contract rows failed: {}", failures.join(", "));
}

fn read(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"hello\0disk").unwrap();
    assert_eq!(disk.read(&root.join("file")).unwrap(), b"hello\0disk");
    assert_eq!(disk.read(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn read_link_target(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"target bytes").unwrap();
    disk.symlink(Path::new("file"), &root.join("link")).unwrap();
    assert_eq!(disk.read(&root.join("link")).unwrap(), b"target bytes");
}

fn write_new(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"original").unwrap();
    assert_eq!(disk.read(&root.join("file")).unwrap(), b"original");
    disk.create_dir(&root.join("dir")).unwrap();
    for name in ["file", "dir"] {
        assert_eq!(disk.write_new(&root.join(name), b"replacement").unwrap_err().kind(), ErrorKind::AlreadyExists);
    }
    assert_eq!(disk.read(&root.join("file")).unwrap(), b"original");
}

fn write_new_links(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("target"), b"original").unwrap();
    disk.symlink(Path::new("target"), &root.join("link")).unwrap();
    disk.symlink(Path::new("missing"), &root.join("dangling")).unwrap();
    for name in ["link", "dangling"] {
        assert_eq!(disk.write_new(&root.join(name), b"replacement").unwrap_err().kind(), ErrorKind::AlreadyExists);
    }
    assert_eq!(disk.read(&root.join("target")).unwrap(), b"original");
    assert_eq!(disk.metadata(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn symlink_metadata(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"").unwrap();
    disk.create_dir(&root.join("dir")).unwrap();
    assert_eq!(disk.symlink_metadata(&root.join("file")).unwrap().kind, EntryKind::File);
    assert_eq!(disk.symlink_metadata(&root.join("dir")).unwrap().kind, EntryKind::Dir);
    assert_eq!(disk.symlink_metadata(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn symlink_metadata_links(disk: &dyn Disk, root: &Path) {
    disk.create_dir(&root.join("dir")).unwrap();
    disk.symlink(Path::new("dir"), &root.join("link")).unwrap();
    assert_eq!(disk.symlink_metadata(&root.join("link")).unwrap().kind, EntryKind::Symlink);
}

fn metadata_links(disk: &dyn Disk, root: &Path) {
    disk.create_dir(&root.join("dir")).unwrap();
    disk.write_new(&root.join("file"), b"").unwrap();
    for (text, name) in [("dir", "dir_link"), ("file", "file_link"), ("missing", "dangling")] {
        disk.symlink(Path::new(text), &root.join(name)).unwrap();
    }
    assert_eq!(disk.metadata(&root.join("dir_link")).unwrap().kind, EntryKind::Dir);
    assert_eq!(disk.metadata(&root.join("file_link")).unwrap().kind, EntryKind::File);
    assert_eq!(disk.metadata(&root.join("dangling")).unwrap_err().kind(), ErrorKind::NotFound);
    disk.set_mode(&root.join("file"), 0o640).unwrap();
    assert_eq!(disk.metadata(&root.join("file_link")).unwrap().mode, 0o640);
}

fn read_link(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"").unwrap();
    disk.symlink(Path::new("../relative/target"), &root.join("link")).unwrap();
    assert_eq!(disk.read_link(&root.join("link")).unwrap(), Path::new("../relative/target"));
    assert!(disk.read_link(&root.join("file")).is_err());
}

fn canonicalize(disk: &dyn Disk, root: &Path) {
    assert_eq!(disk.canonicalize(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn canonicalize_links(disk: &dyn Disk, root: &Path) {
    disk.create_dir_all(&root.join("x/y")).unwrap();
    disk.symlink(Path::new("x/y"), &root.join("l")).unwrap();
    disk.symlink(Path::new("missing"), &root.join("dangling")).unwrap();
    disk.symlink(Path::new("b"), &root.join("a")).unwrap();
    disk.symlink(Path::new("a"), &root.join("b")).unwrap();
    assert_eq!(disk.canonicalize(&root.join("l/..")).unwrap(), root.join("x"));
    assert!(disk.canonicalize(&root.join("dangling")).is_err());
    assert!(disk.canonicalize(&root.join("a")).is_err());
}

fn canonicalize_no_search(disk: &dyn Disk, root: &Path) {
    disk.create_dir(&root.join("locked")).unwrap();
    disk.write_new(&root.join("locked/file"), b"").unwrap();
    disk.set_mode(&root.join("locked"), 0o000).unwrap();
    let result = disk.canonicalize(&root.join("locked/file"));
    disk.set_mode(&root.join("locked"), 0o700).unwrap();
    assert_eq!(
        result.expect_err("needs a non-root user: root ignores search permission").kind(),
        ErrorKind::PermissionDenied
    );
}

fn read_dir(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("z"), b"").unwrap();
    disk.create_dir(&root.join("a")).unwrap();
    let mut names = disk.read_dir(root).unwrap();
    names.sort();
    assert_eq!(names, vec![OsString::from("a"), OsString::from("z")]);
    assert_eq!(disk.read_dir(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn read_dir_link(disk: &dyn Disk, root: &Path) {
    disk.symlink(Path::new("missing"), &root.join("dangling")).unwrap();
    assert_eq!(disk.read_dir(root).unwrap(), vec![OsString::from("dangling")]);
}

fn create_dir(disk: &dyn Disk, root: &Path) {
    disk.create_dir(&root.join("dir")).unwrap();
    disk.write_new(&root.join("file"), b"").unwrap();
    for name in ["dir", "file"] {
        assert_eq!(disk.create_dir(&root.join(name)).unwrap_err().kind(), ErrorKind::AlreadyExists);
    }
    assert_eq!(disk.create_dir(&root.join("missing/child")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn create_dir_links(disk: &dyn Disk, root: &Path) {
    disk.create_dir(&root.join("dir")).unwrap();
    disk.symlink(Path::new("dir"), &root.join("link")).unwrap();
    disk.symlink(Path::new("missing"), &root.join("dangling")).unwrap();
    for name in ["link", "dangling"] {
        assert_eq!(disk.create_dir(&root.join(name)).unwrap_err().kind(), ErrorKind::AlreadyExists);
    }
}

fn create_dir_all(disk: &dyn Disk, root: &Path) {
    disk.create_dir_all(&root.join("a/b/c")).unwrap();
    assert_eq!(disk.metadata(&root.join("a/b/c")).unwrap().kind, EntryKind::Dir);
    assert!(disk.create_dir_all(&root.join("a/b/c")).is_ok());
}

fn remove_dir(disk: &dyn Disk, root: &Path) {
    disk.create_dir(&root.join("empty")).unwrap();
    disk.create_dir(&root.join("nonempty")).unwrap();
    disk.write_new(&root.join("nonempty/file"), b"").unwrap();
    disk.remove_dir(&root.join("empty")).unwrap();
    assert_eq!(disk.metadata(&root.join("empty")).unwrap_err().kind(), ErrorKind::NotFound);
    assert!(disk.remove_dir(&root.join("nonempty")).is_err());
    assert_eq!(disk.remove_dir(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn remove_file(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"").unwrap();
    disk.remove_file(&root.join("file")).unwrap();
    assert_eq!(disk.metadata(&root.join("file")).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(disk.remove_file(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn remove_file_link(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("target"), b"kept").unwrap();
    disk.symlink(Path::new("target"), &root.join("link")).unwrap();
    disk.remove_file(&root.join("link")).unwrap();
    assert_eq!(disk.symlink_metadata(&root.join("link")).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(disk.read(&root.join("target")).unwrap(), b"kept");
}

fn rename(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("source"), b"moved").unwrap();
    disk.write_new(&root.join("destination"), b"replaced").unwrap();
    disk.rename(&root.join("source"), &root.join("destination")).unwrap();
    assert_eq!(disk.read(&root.join("destination")).unwrap(), b"moved");
    assert_eq!(disk.metadata(&root.join("source")).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(disk.rename(&root.join("missing"), &root.join("other")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn rename_folder(disk: &dyn Disk, root: &Path) {
    let source = root.join("source");
    let destination = root.join("destination");
    disk.create_dir(&source).unwrap();
    disk.write_new(&source.join("child"), b"moved").unwrap();
    disk.rename(&source, &destination).unwrap();
    assert_eq!(disk.read(&destination.join("child")).unwrap(), b"moved");
    assert_eq!(disk.metadata(&source).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(disk.read(&source.join("child")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn rename_onto_folder(disk: &dyn Disk, root: &Path) {
    let source = root.join("source");
    let folder = root.join("folder");
    disk.write_new(&source, b"original").unwrap();
    disk.create_dir(&folder).unwrap();
    disk.write_new(&folder.join("child"), b"kept").unwrap();
    assert!(disk.rename(&source, &folder).is_err());
    assert_eq!(disk.read(&source).unwrap(), b"original");
    assert_eq!(disk.metadata(&folder).unwrap().kind, EntryKind::Dir);
    assert_eq!(disk.read(&folder.join("child")).unwrap(), b"kept");
}

fn rename_link(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("source"), b"moved").unwrap();
    disk.write_new(&root.join("target"), b"kept").unwrap();
    disk.symlink(Path::new("target"), &root.join("destination")).unwrap();
    disk.rename(&root.join("source"), &root.join("destination")).unwrap();
    assert_eq!(disk.symlink_metadata(&root.join("destination")).unwrap().kind, EntryKind::File);
    assert_eq!(disk.read(&root.join("destination")).unwrap(), b"moved");
    assert_eq!(disk.read(&root.join("target")).unwrap(), b"kept");
}

fn hard_link(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("source"), b"linked").unwrap();
    disk.hard_link(&root.join("source"), &root.join("link")).unwrap();
    assert_eq!(disk.read(&root.join("link")).unwrap(), b"linked");
    assert_eq!(disk.hard_link(&root.join("source"), &root.join("link")).unwrap_err().kind(), ErrorKind::AlreadyExists);
}

fn hard_link_dangling(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("source"), b"").unwrap();
    disk.symlink(Path::new("missing"), &root.join("dangling")).unwrap();
    assert_eq!(disk.hard_link(&root.join("source"), &root.join("dangling")).unwrap_err().kind(), ErrorKind::AlreadyExists);
}

fn symlink(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"").unwrap();
    disk.symlink(Path::new("missing"), &root.join("dangling")).unwrap();
    assert_eq!(disk.symlink_metadata(&root.join("dangling")).unwrap().kind, EntryKind::Symlink);
    for name in ["file", "dangling"] {
        assert_eq!(disk.symlink(Path::new("target"), &root.join(name)).unwrap_err().kind(), ErrorKind::AlreadyExists);
    }
}

fn set_mode(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"").unwrap();
    disk.set_mode(&root.join("file"), 0o640).unwrap();
    assert_eq!(disk.metadata(&root.join("file")).unwrap().mode, 0o640);
}
