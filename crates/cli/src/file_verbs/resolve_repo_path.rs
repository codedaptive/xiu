use super::{normalise_repo_path, plain_path, slashed_path};
use std::path::{Path, PathBuf};

/// A file verb's path resolved in the repository `repo`: the normalised relative path with forward slashes, and the
/// absolute target to read and write, placed by `files::resolve_path` without following a link at the target (the
/// link's own location is returned, Windows' verbatim prefix removed). A link at the target is checked by
/// `resolve_path` following it. A folder that does not exist yet passes. Refused with a one-sentence reason when
/// `normalise_repo_path` refuses the path, when the repository cannot be read, when the path or the link at the
/// target leads outside the repository ("leads out of the repository"; a dangling link at the target is judged by its
/// own text), and when the followed call fails in any other way ("is a link that cannot be resolved"), a Disk error
/// on an unreadable link text included. Any other refusal of the unfollowed call (a dangling folder link) is left for
/// the later files check, `check_target` or the batch walls check, to answer.
pub fn resolve_repo_path(repo: &Path, path: &str) -> Result<(String, PathBuf), String> {
    let relative = normalise_repo_path(path)?;
    let repo = std::fs::canonicalize(repo)
        .map_err(|error| format!("The repository {} cannot be read: {error}.", repo.display()))?;
    let target = match files::resolve_path(&repo, None, &relative, false) {
        Ok(location) => {
            // The followed call repeats the locate and root check that just passed, so it can fail only at the
            // final link: its target outside the root, or a dangling or otherwise unresolvable link.
            files::resolve_path(&repo, None, &relative, true).map_err(|error| {
                if error.is_outside_root() {
                    format!("`{path}` leads out of the repository.")
                } else {
                    format!("`{path}` is a link that cannot be resolved.")
                }
            })?;
            location
        }
        Err(error) if error.is_outside_root() => return Err(format!("`{path}` leads out of the repository.")),
        // Any other refusal is answered by the later files check, with its own reason.
        Err(_) => repo.join(&relative),
    };
    Ok((slashed_path(&relative), plain_path(target, cfg!(windows))))
}
