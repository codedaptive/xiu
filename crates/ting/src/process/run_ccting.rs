use crate::parse::check_index_root;
use crate::process::Host;
use crate::process::Spawner;
use crate::process::ccting_args;
use crate::process::locate_ccting;
use crate::process::read_output;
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
