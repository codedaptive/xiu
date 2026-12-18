use std::path::Path;
use std::time::Instant;

pub trait MootRunner {
    fn run(&mut self, program: &Path, args: &[String], deadline: Instant) -> bool;
}
