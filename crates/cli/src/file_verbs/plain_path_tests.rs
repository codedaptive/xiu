// codechi:test zut
use super::plain_path;
use std::ffi::OsString;
use std::path::PathBuf;

#[test]
fn plain_path_removes_the_verbatim_prefix_from_drive_and_unc_paths_only() {
    let rows: [(&str, bool, &str); 11] = [
        (r"\\?\C:\Users\me\repo\a.txt", true, r"C:\Users\me\repo\a.txt"),
        (r"\\?\d:\x", true, r"d:\x"),
        (r"\\?\UNC\server\share\repo\a.txt", true, r"\\server\share\repo\a.txt"),
        (
            r"\\?\Volume{1b3b1146-4076-11e1-84aa-806e6f6e6963}\a.txt",
            true,
            r"\\?\Volume{1b3b1146-4076-11e1-84aa-806e6f6e6963}\a.txt",
        ),
        (r"\\?\C:", true, r"\\?\C:"),
        (r"\\?\1:\x", true, r"\\?\1:\x"),
        (r"\\.\COM1", true, r"\\.\COM1"),
        (r"C:\Users\me\a.txt", true, r"C:\Users\me\a.txt"),
        ("/home/me/repo/a.txt", true, "/home/me/repo/a.txt"),
        (r"\\?\C:\Users\me\repo\a.txt", false, r"\\?\C:\Users\me\repo\a.txt"),
        (r"\\?\UNC\server\share\a.txt", false, r"\\?\UNC\server\share\a.txt"),
    ];
    for (given, windows, want) in rows {
        assert_eq!(plain_path(PathBuf::from(given), windows), PathBuf::from(want), "{given:?} windows={windows}");
    }
    let not_utf8 = not_utf8_verbatim_path();
    assert_eq!(plain_path(not_utf8.clone(), true), not_utf8, "a path that is not UTF-8");
}

/// `\\?\C:\` followed by a name that is not valid UTF-8 on this platform.
fn not_utf8_verbatim_path() -> PathBuf {
    #[cfg(unix)]
    let name: OsString = std::os::unix::ffi::OsStringExt::from_vec(vec![0xff, 0xfe]);
    #[cfg(windows)]
    let name: OsString = std::os::windows::ffi::OsStringExt::from_wide(&[0xd800]);
    PathBuf::from(r"\\?\C:\").join(name)
}
