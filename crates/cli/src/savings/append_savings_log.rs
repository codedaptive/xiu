use std::path::Path;

const BOUND: u64 = 16 * 1024 * 1024;

pub(crate) fn append_savings_log(disk: &dyn files::Disk, log: &Path, line: &str) {
    let existing = disk.symlink_metadata(log);
    if existing.as_ref().is_ok_and(|entry| entry.kind == files::EntryKind::Symlink) {
        return;
    }
    let Some(folder) = log.parent() else {
        return;
    };
    if disk.create_dir_all(folder).is_err() {
        return;
    }
    if existing.is_ok()
        && std::fs::symlink_metadata(log).is_ok_and(|meta| meta.len() >= BOUND)
        && disk.rename(log, &log.with_extension("jsonl.1")).is_err()
    {
        return;
    }
    let _ = disk.append(log, format!("{line}\n").as_bytes());
}
