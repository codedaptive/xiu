use crate::ccting_args::ccting_args;
use crate::check_index_root::check_index_root;
use crate::host::Host;
use crate::locate_ccting::locate_ccting;
use crate::read_output::read_output;
use crate::spawner::Spawner;
use crate::TingError;
use std::path::Path;

pub(crate) fn run_ccting(
    host: &dyn Host,
    spawner: &dyn Spawner,
    repo: &Path,
    command: &str,
    operands: &[&str],
    stdin: Option<&[u8]>,
) -> Result<String, TingError> {
    let root = host.canonicalize(repo).map_err(|_| TingError::NotAvailable)?;
    if !host.is_dir(&root) {
        return Err(TingError::NotAvailable);
    }
    let ccting = locate_ccting(host).ok_or(TingError::NotAvailable)?;
    let output = spawner.run(&ccting, &ccting_args(command, repo, operands), stdin)?;
    let text = read_output(output.code, output.stdout, output.stderr)?;
    check_index_root(&text, &root)?;
    Ok(text)
}
