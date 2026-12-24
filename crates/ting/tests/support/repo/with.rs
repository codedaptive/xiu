use super::{init_repo, scratch_root, Repo, ScratchState};
use std::time::{SystemTime, UNIX_EPOCH};

impl Repo {
    pub fn with(prefix: &str, files: &[(&str, &str)]) -> Self {
        let state = ScratchState::new();
        let path = scratch_root().join(format!(
            "{prefix}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        std::env::set_var("TING_TEST_REPO", &path);
        let repo = Self(path.clone(), state, path);
        for (file, contents) in files {
            let path = repo.0.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, contents).unwrap();
        }
        init_repo::init_repo(&repo.0).unwrap_or_else(|message| panic!("{message}"));
        repo
    }
}
