use super::handle_mcp_message;
use crate::args::{UsageError, VerbCall};
use serde_json::Value;
use std::io::{BufRead, Write};

pub fn serve_mcp(
    input: &mut dyn BufRead,
    output: &mut dyn Write,
    run: &mut dyn FnMut(VerbCall) -> Result<Value, UsageError>,
    after: &mut dyn FnMut(),
) -> std::io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(response) = handle_mcp_message(&line, run) {
            writeln!(output, "{response}")?;
            output.flush()?;
            after();
        }
    }
    Ok(())
}
