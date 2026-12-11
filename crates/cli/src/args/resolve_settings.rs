use std::path::Path;

use super::{Settings, SharedFlags, UsageError};

/// Applies the environment to the shared flags: CODECHI_FORMAT, CODECHI_NO_COLOR and CODECHI_REPO. A flag wins over
/// its variable, and a relative repository is taken from `cwd`. The zone walls come from CODETEAM_ZONE_WALLS, None
/// when it is unset or empty. Reads no files.
pub fn resolve_settings(
    flags: &SharedFlags,
    env: &dyn Fn(&str) -> Option<String>,
    cwd: &Path,
) -> Result<Settings, UsageError> {
    let format_json = match env("CODECHI_FORMAT").as_deref() {
        None | Some("" | "text") => false,
        Some("json") => true,
        Some(_) => return Err(UsageError { message: "CODECHI_FORMAT must be text or json".to_string() }),
    };
    let repo = flags.repo.clone().or_else(|| env("CODECHI_REPO").filter(|repo| !repo.is_empty()));
    Ok(Settings {
        json: flags.json || format_json,
        quiet: flags.quiet,
        no_color: env("CODECHI_NO_COLOR").as_deref() == Some("1"),
        repo: repo.map_or_else(|| cwd.to_path_buf(), |repo| cwd.join(repo)),
        walls: env("CODETEAM_ZONE_WALLS").filter(|walls| !walls.is_empty()),
    })
}
