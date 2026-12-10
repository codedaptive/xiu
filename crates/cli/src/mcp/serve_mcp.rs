use super::handle_mcp_message;
use crate::answer::Answer;
use crate::args::{UsageError, VerbCall};
use std::io::{BufRead, Write};

/// The MCP server loop: each non-blank input line is one message, each response one output line, flushed at once
/// so the client sees it. Ends when the input ends.
pub fn serve_mcp(
    input: &mut dyn BufRead,
    output: &mut dyn Write,
    run: &mut dyn FnMut(VerbCall) -> Result<Answer, UsageError>,
) -> std::io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(response) = handle_mcp_message(&line, run) {
            writeln!(output, "{response}")?;
            output.flush()?;
        }
    }
    Ok(())
}
