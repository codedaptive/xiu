use crate::process::SpawnOutput;
use crate::process::Spawner;
use crate::process::ccting_command;
use crate::process::spawn_error;
use crate::process::wait_error;
use crate::TingError;
use std::ffi::OsString;
use std::io::Write;
use std::path::Path;

pub(crate) struct LiveSpawner;

impl Spawner for LiveSpawner {
    fn run(&self, program: &Path, args: &[OsString], stdin: Option<&[u8]>) -> Result<SpawnOutput, TingError> {
        let mut child = ccting_command(program, args, stdin.is_some())
            .spawn()
            .map_err(spawn_error)?;
        let pipe = child.stdin.take();
        let output = std::thread::scope(|scope| {
            if let (Some(mut pipe), Some(bytes)) = (pipe, stdin) {
                scope.spawn(move || {
                    let _ = pipe.write_all(bytes);
                });
            }
            child.wait_with_output()
        })
        .map_err(wait_error)?;
        Ok(SpawnOutput { code: output.status.code(), stdout: output.stdout, stderr: output.stderr })
    }
}
