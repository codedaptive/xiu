// codechi:test zut
use std::path::{Path, PathBuf};

use super::{resolve_settings, SharedFlags};

#[test]
fn resolve_settings_applies_the_environment_under_the_flags() {
    // (json flag, quiet flag, repo flag, environment, Ok((json, quiet, no_color, repo, walls)) or Err(message))
    type Expected = Result<(bool, bool, bool, &'static str, Option<&'static str>), &'static str>;
    type Row = (bool, bool, Option<&'static str>, &'static [(&'static str, &'static str)], Expected);
    let rows: [Row; 17] = [
        (false, false, None, &[], Ok((false, false, false, "/work", None))),
        (true, true, None, &[], Ok((true, true, false, "/work", None))),
        (false, false, None, &[("CODECHI_FORMAT", "json")], Ok((true, false, false, "/work", None))),
        (false, false, None, &[("CODECHI_FORMAT", "text")], Ok((false, false, false, "/work", None))),
        (false, false, None, &[("CODECHI_FORMAT", "")], Ok((false, false, false, "/work", None))),
        (true, false, None, &[("CODECHI_FORMAT", "text")], Ok((true, false, false, "/work", None))),
        (false, false, None, &[("CODECHI_FORMAT", "yaml")], Err("CODECHI_FORMAT must be text or json")),
        (false, false, None, &[("CODECHI_NO_COLOR", "1")], Ok((false, false, true, "/work", None))),
        (false, false, None, &[("CODECHI_NO_COLOR", "true")], Ok((false, false, false, "/work", None))),
        (false, false, None, &[("CODECHI_REPO", "/env/repo")], Ok((false, false, false, "/env/repo", None))),
        (false, false, None, &[("CODECHI_REPO", "rel")], Ok((false, false, false, "/work/rel", None))),
        (false, false, None, &[("CODECHI_REPO", "")], Ok((false, false, false, "/work", None))),
        (false, false, Some("/flag/repo"), &[("CODECHI_REPO", "/env/repo")], Ok((false, false, false, "/flag/repo", None))),
        (false, false, Some("sub"), &[], Ok((false, false, false, "/work/sub", None))),
        (false, false, None, &[("CODETEAM_ZONE_WALLS", "")], Ok((false, false, false, "/work", None))),
        (
            false,
            false,
            None,
            &[("CODETEAM_ZONE_WALLS", "crates/a:crates/b")],
            Ok((false, false, false, "/work", Some("crates/a:crates/b"))),
        ),
        (false, false, None, &[("CODETEAM_ZONE_WALLS", "crates/a")], Ok((false, false, false, "/work", Some("crates/a")))),
    ];
    for (json, quiet, repo, vars, expected) in rows {
        let flags = SharedFlags { json, quiet, repo: repo.map(str::to_string), ..SharedFlags::default() };
        let env = |name: &str| vars.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string());
        let got = resolve_settings(&flags, &env, Path::new("/work"))
            .map(|s| (s.json, s.quiet, s.no_color, s.repo, s.walls))
            .map_err(|error| error.message);
        let expected = expected
            .map(|(json, quiet, no_color, repo, walls)| (json, quiet, no_color, PathBuf::from(repo), walls.map(str::to_string)));
        assert_eq!(got, expected.map_err(str::to_string), "{vars:?} {repo:?}");
    }
}
