#[cfg(unix)]
use super::o_nofollow::O_NOFOLLOW;
use std::fs::OpenOptions;

#[cfg(unix)]
pub(super) fn no_follow(options: &mut OpenOptions) {
    use std::os::unix::fs::OpenOptionsExt;
    if let Some(flag) = O_NOFOLLOW {
        options.custom_flags(flag);
    }
}

#[cfg(windows)]
pub(super) fn no_follow(options: &mut OpenOptions) {
    use std::os::windows::fs::OpenOptionsExt;
    options.custom_flags(0x0020_0000);
}

#[cfg(not(any(unix, windows)))]
pub(super) fn no_follow(_options: &mut OpenOptions) {}
