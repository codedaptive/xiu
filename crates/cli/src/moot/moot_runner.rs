use std::path::{Path, PathBuf};
use std::time::Instant;

pub trait MootRunner {
    fn locate(&self, env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf>;
    fn run(&self, program: &Path, args: &[String], deadline: Instant) -> bool;
}
