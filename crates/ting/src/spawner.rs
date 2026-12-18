use crate::spawn_output::SpawnOutput;
use crate::TingError;
use std::ffi::OsString;
use std::path::Path;

pub(crate) trait Spawner {
    fn run(&self, program: &Path, args: &[OsString], stdin: Option<&[u8]>) -> Result<SpawnOutput, TingError>;
}
