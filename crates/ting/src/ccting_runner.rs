use crate::TingError;
use std::path::Path;

pub(crate) trait CctingRunner {
    fn run(&self, repo: &Path, command: &str, operands: &[&str], stdin: Option<&[u8]>) -> Result<String, TingError>;
}
