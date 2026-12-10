use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

/// The log's bound: at or past 16 MiB it becomes `savings.jsonl.1` before the next line is written.
const BOUND: u64 = 16 * 1024 * 1024;

/// Appends one line to the savings log in one write, making its folder; every failure is silent.
///
/// A log at or past the bound is first renamed to `savings.jsonl.1`, replacing the older file; the rename moves a
/// name, never writing through a link. A link found at the log's path beforehand stops the write. The open itself
/// refuses a link only where this OS's no-follow flag is confirmed (`no_follow` below); on any other unix only the
/// check before the open guards the log. On Windows any reparse point counts as a link.
pub(crate) fn append_savings_log(log: &Path, line: &str) {
    let existing = fs::symlink_metadata(log).ok();
    if existing.as_ref().is_some_and(is_link) {
        return;
    }
    let Some(folder) = log.parent() else {
        return;
    };
    if fs::create_dir_all(folder).is_err() {
        return;
    }
    // A log that cannot be moved aside is left alone rather than let past the bound.
    if existing.is_some_and(|meta| meta.len() >= BOUND) && fs::rename(log, log.with_extension("jsonl.1")).is_err() {
        return;
    }
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    no_follow(&mut options);
    let Ok(mut file) = options.open(log) else {
        return;
    };
    // Opened with FILE_FLAG_OPEN_REPARSE_POINT, the handle is the reparse point itself, so its attributes show one.
    #[cfg(windows)]
    {
        if file.metadata().is_ok_and(|meta| is_link(&meta)) {
            return;
        }
    }
    // A write that fails changes nothing the caller sees: the count stands and the log misses one line.
    let _ = file.write_all(format!("{line}\n").as_bytes());
}

/// Whether the path is a link: a symlink, or on Windows any reparse point.
fn is_link(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT
        if meta.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    meta.file_type().is_symlink()
}

// O_NOFOLLOW from each OS's headers: an open of a symlink fails instead of opening its target.
// macOS and iOS: sys/fcntl.h (MacOSX SDK); FreeBSD, DragonFly, NetBSD, OpenBSD: sys/fcntl.h.
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "dragonfly",
    target_os = "netbsd",
    target_os = "openbsd"
))]
const O_NOFOLLOW: Option<i32> = Some(0x0100);
// Linux and Android on x86, x86_64 and riscv64: asm-generic/fcntl.h.
#[cfg(all(
    any(target_os = "linux", target_os = "android"),
    any(target_arch = "x86", target_arch = "x86_64", target_arch = "riscv64")
))]
const O_NOFOLLOW: Option<i32> = Some(0o400000);
// Linux and Android on arm and aarch64: their own asm/fcntl.h, which moves the flag.
#[cfg(all(any(target_os = "linux", target_os = "android"), any(target_arch = "arm", target_arch = "aarch64")))]
const O_NOFOLLOW: Option<i32> = Some(0o100000);
// Any other unix: the value is not confirmed here, so the open follows links and only the symlink_metadata check
// before it guards the log.
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "dragonfly",
        target_os = "netbsd",
        target_os = "openbsd",
        all(
            any(target_os = "linux", target_os = "android"),
            any(
                target_arch = "x86",
                target_arch = "x86_64",
                target_arch = "riscv64",
                target_arch = "arm",
                target_arch = "aarch64"
            )
        )
    ))
))]
const O_NOFOLLOW: Option<i32> = None;

#[cfg(unix)]
fn no_follow(options: &mut OpenOptions) {
    use std::os::unix::fs::OpenOptionsExt;
    if let Some(flag) = O_NOFOLLOW {
        options.custom_flags(flag);
    }
}

#[cfg(windows)]
fn no_follow(options: &mut OpenOptions) {
    use std::os::windows::fs::OpenOptionsExt;
    // FILE_FLAG_OPEN_REPARSE_POINT: open a reparse point itself, not what it points to.
    options.custom_flags(0x0020_0000);
}

#[cfg(not(any(unix, windows)))]
fn no_follow(_options: &mut OpenOptions) {}
