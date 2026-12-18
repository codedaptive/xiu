use crate::ccting_runner::CctingRunner;
use crate::live_host::LiveHost;
use crate::live_spawner::LiveSpawner;
use crate::run_ccting::run_ccting;
use crate::TingError;
use std::path::Path;

pub(crate) struct LiveRunner;

impl CctingRunner for LiveRunner {
    fn run(&self, repo: &Path, command: &str, operands: &[&str], stdin: Option<&[u8]>) -> Result<String, TingError> {
        run_ccting(&LiveHost, &LiveSpawner, repo, command, operands, stdin)
    }
}
