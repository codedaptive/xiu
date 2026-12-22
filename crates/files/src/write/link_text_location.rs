use super::outside_root::outside_root;
use crate::disk::Disk;
use crate::FilesError;
use std::path::{Component, Path, PathBuf};

pub(crate) fn link_text_location(
    disk: &dyn Disk,
    root: &Path,
    canonical_root: &Path,
    path: &Path,
    link: &Path,
) -> Result<(), FilesError> {
    let text =
        disk.read_link(link).map_err(|source| FilesError::Disk { path: path.to_path_buf(), action: "resolve", source })?;
    if !leads_to(disk, &link.parent().unwrap_or(link).join(text)).starts_with(canonical_root) {
        return Err(outside_root(root, canonical_root, path));
    }
    Ok(())
}

fn leads_to(disk: &dyn Disk, text: &Path) -> PathBuf {
    let (mut location, rest) = text
        .ancestors()
        .find_map(|ancestor| disk.canonicalize(ancestor).ok().map(|canonical| (canonical, ancestor)))
        .map_or((PathBuf::new(), text), |(canonical, ancestor)| {
            (canonical, text.strip_prefix(ancestor).unwrap_or(Path::new("")))
        });
    for component in rest.components() {
        match component {
            Component::Normal(part) => location.push(part),
            Component::ParentDir => {
                location.pop();
            }
            _ => {}
        }
    }
    location
}
