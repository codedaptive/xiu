use std::path::{Path, PathBuf};

use super::{resolve_settings, SharedFlags};

#[test]
fn resolve_settings_applies_the_environment_under_the_flags() {
    // (json flag, quiet flag, repo flag, environment, Ok((json, quiet, no_color, repo)) or Err(message))
    type Row = (bool, bool, Option<&'static str>, &'static [(&'static str, &'static str)], Result<(bool, bool, bool, &'static str), &'static str>);
    let rows: [Row; 14] = [
        (false, false, None, &[], Ok((false, false, false, "/work"))),
        (true, true, None, &[], Ok((true, true, false, "/work"))),
        (false, false, None, &[("CODECHI_FORMAT", "json")], Ok((true, false, false, "/work"))),
        (false, false, None, &[("CODECHI_FORMAT", "text")], Ok((false, false, false, "/work"))),
        (false, false, None, &[("CODECHI_FORMAT", "")], Ok((false, false, false, "/work"))),
        (true, false, None, &[("CODECHI_FORMAT", "text")], Ok((true, false, false, "/work"))),
        (false, false, None, &[("CODECHI_FORMAT", "yaml")], Err("CODECHI_FORMAT must be text or json")),
        (false, false, None, &[("CODECHI_NO_COLOR", "1")], Ok((false, false, true, "/work"))),
        (false, false, None, &[("CODECHI_NO_COLOR", "true")], Ok((false, false, false, "/work"))),
        (false, false, None, &[("CODECHI_REPO", "/env/repo")], Ok((false, false, false, "/env/repo"))),
        (false, false, None, &[("CODECHI_REPO", "rel")], Ok((false, false, false, "/work/rel"))),
        (false, false, None, &[("CODECHI_REPO", "")], Ok((false, false, false, "/work"))),
        (false, false, Some("/flag/repo"), &[("CODECHI_REPO", "/env/repo")], Ok((false, false, false, "/flag/repo"))),
        (false, false, Some("sub"), &[], Ok((false, false, false, "/work/sub"))),
    ];
    for (json, quiet, repo, vars, expected) in rows {
        let flags = SharedFlags { json, quiet, repo: repo.map(str::to_string), ..SharedFlags::default() };
        let env = |name: &str| vars.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string());
        let got = resolve_settings(&flags, &env, Path::new("/work"))
            .map(|s| (s.json, s.quiet, s.no_color, s.repo))
            .map_err(|error| error.message);
        let expected = expected.map(|(json, quiet, no_color, repo)| (json, quiet, no_color, PathBuf::from(repo)));
        assert_eq!(got, expected.map_err(str::to_string), "{vars:?} {repo:?}");
    }
}
