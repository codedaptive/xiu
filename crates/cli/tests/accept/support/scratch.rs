use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Scratch {
    pub(super) base: PathBuf,
    repo: PathBuf,
    pub(super) home: PathBuf,
}

impl Scratch {
    pub fn new(label: &str) -> Scratch {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock before 1970").as_nanos();
        let raw = std::env::temp_dir().join(format!("xiu-accept-{label}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&raw).expect("create scratch folder");
        // Canonical, so paths compare equal to what ccxiu reports (macOS: /var is /private/var).
        let base = fs::canonicalize(&raw).expect("canonicalize scratch folder");
        // The value exists before anything else can fail, so a failing create or git init panics with it alive
        // and Drop removes the folder.
        let scratch = Scratch { repo: base.join("repo"), home: base.join("home"), base };
        fs::create_dir_all(&scratch.repo).expect("create repo folder");
        fs::create_dir_all(&scratch.home).expect("create home folder");
        let status = Command::new("git")
            .args(["-c", "init.defaultBranch=main", "init", "-q"])
            .current_dir(&scratch.repo)
            .status()
            .expect("run git init");
        assert!(status.success(), "git init failed in {}", scratch.repo.display());
        scratch
    }

    pub fn repo(&self) -> &Path {
        &self.repo
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.repo.join(rel)
    }

    pub fn write(&self, rel: &str, bytes: &[u8]) {
        let path = self.path(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|e| panic!("create {}: {e}", parent.display()));
        }
        fs::write(&path, bytes).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
    }

    pub fn read(&self, rel: &str) -> Vec<u8> {
        let path = self.path(rel);
        fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
    }

    pub fn exists(&self, rel: &str) -> bool {
        self.path(rel).exists()
    }

    pub fn empty_dir(&self, name: &str) -> PathBuf {
        let dir = self.base.join(name);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("create {}: {e}", dir.display()));
        dir
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let base = self.base.display();
        let problems = match self.teardown() {
            Ok(problems) => problems,
            Err(reason) => return report(&format!("Scratch teardown refused; folder kept: {base}\n{reason}")),
        };
        if !problems.is_empty() {
            return report(&format!("Scratch teardown failed; folder kept: {base}\n{}", problems.join("\n")));
        }
        make_writable(&self.base);
        if let Err(e) = fs::remove_dir_all(&self.base) {
            report(&format!("Scratch teardown failed; could not remove {base}: {e}"));
        }
    }
}

fn report(message: &str) {
    eprintln!("{message}");
    if !std::thread::panicking() {
        panic!("{message}");
    }
}

#[cfg(unix)]
fn make_writable(path: &Path) {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let Ok(checked) = fs::symlink_metadata(path) else { return };
    if !checked.is_dir() {
        return;
    }
    let Ok(folder) = fs::File::open(path) else { return };
    let Ok(opened) = folder.metadata() else { return };
    if (opened.dev(), opened.ino()) != (checked.dev(), checked.ino()) {
        return;
    }
    let _ = folder.set_permissions(fs::Permissions::from_mode(opened.mode() | 0o700));
    make_entries_writable(path);
}

#[cfg(not(unix))]
fn make_writable(path: &Path) {
    let Ok(meta) = fs::symlink_metadata(path) else { return };
    if meta.file_type().is_symlink() {
        return;
    }
    let mut perms = meta.permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perms.set_readonly(false);
    let _ = fs::set_permissions(path, perms);
    make_entries_writable(path);
}

fn make_entries_writable(path: &Path) {
    let Ok(entries) = fs::read_dir(path) else { return };
    for entry in entries.flatten() {
        make_writable(&entry.path());
    }
}
