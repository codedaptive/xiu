// codechi:test zut
use std::path::PathBuf;

use super::savings_paths;

#[test]
fn savings_paths_finds_the_home_folder() {
    // (HOME, USERPROFILE, the home folder): the platform's own variable wins when both are set.
    let rows: [(Option<&str>, Option<&str>, Option<&str>); 6] = [
        (Some("/home/a"), None, Some("/home/a")),
        #[cfg(not(windows))]
        (Some("/home/a"), Some("/users/b"), Some("/home/a")),
        #[cfg(windows)]
        (Some("/home/a"), Some("/users/b"), Some("/users/b")),
        (Some(""), Some("/users/b"), Some("/users/b")),
        (Some("/home/a"), Some(""), Some("/home/a")),
        (None, Some("/users/b"), Some("/users/b")),
        (None, Some(""), None),
    ];
    for (home, profile, want) in rows {
        let env = |name: &str| match name {
            "HOME" => home.map(str::to_string),
            "USERPROFILE" => profile.map(str::to_string),
            _ => None,
        };
        let want = want.map(|h| {
            let h = PathBuf::from(h);
            (h.join(".config/ccxiu/config.toml"), h.join(".local/state/ccxiu/savings.jsonl"))
        });
        assert_eq!(savings_paths(&env), want, "HOME {home:?} USERPROFILE {profile:?}");
    }
}
