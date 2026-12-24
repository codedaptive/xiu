use super::{remove_scratch, scratch_root, Repo};

impl Drop for Repo {
    fn drop(&mut self) {
        let result = match self.1.finish() {
            Ok(()) => remove_scratch(&scratch_root(), &self.2, &self.0),
            Err(message) => Err(format!("{message}; kept repository folder {}", self.0.display())),
        };
        std::env::remove_var("TING_TEST_REPO");
        if let Err(message) = result {
            if std::thread::panicking() {
                eprintln!("{message}");
            } else {
                panic!("{message}");
            }
        }
    }
}
