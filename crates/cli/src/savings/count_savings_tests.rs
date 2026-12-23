// codechi:test zut
use super::count_savings;
use crate::answer::{file_answer, Outcome};
use crate::args::Verb;
use files::{Disk, EntryKind, MemoryDisk};
use std::path::Path;

#[test]
fn count_savings_logs_through_disk() {
    let answer = file_answer(Verb::Write, Outcome::Planned, vec![], None);
    let env = |key: &str| (key == "HOME").then(|| "/state".to_owned());
    let folder = Path::new("/state/.local/state/ccxiu");
    let log = folder.join("savings.jsonl");
    let target = Path::new("/state/target");
    let line = concat!(
        r#"{"time":"1970-01-01T00:00:00Z","folder":"/repo","verb":"write","output_tokens":2,"#,
        r#""baseline_tokens":0,"session":"","files":[]}"#, "\n"
    );
    for (case, path, expected) in [
        ("missing folder", log.as_path(), line.to_owned()),
        ("existing log", log.as_path(), format!("{{}}\n{line}")),
        ("symlink", target, "untouched".to_owned()),
    ] {
        let disk = MemoryDisk::new();
        if case != "missing folder" {
            disk.create_dir_all(folder).unwrap();
            if case == "symlink" {
                disk.write_new(target, b"untouched").unwrap();
                disk.symlink(target, &log).unwrap();
            } else {
                disk.write_new(&log, b"{}\n").unwrap();
            }
        }
        count_savings(&disk, &answer, 8, Path::new("/repo"), &env, 0, &mut |w| panic!("{case}: {w}"));
        assert_eq!(disk.metadata(folder).unwrap().kind, EntryKind::Dir, "{case}");
        assert_eq!(disk.read(path).unwrap(), expected.as_bytes(), "{case}");
    }
}
