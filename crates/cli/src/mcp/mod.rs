//! The MCP server: `ccxiu serve --mcp`, JSON-RPC over stdin and stdout.

mod handle_mcp_message;
#[cfg(test)]
mod handle_mcp_message_tests;
mod mcp_tools;
#[cfg(test)]
mod mcp_tools_tests;
mod serve_mcp;
#[cfg(test)]
mod serve_mcp_tests;

pub use handle_mcp_message::handle_mcp_message;
pub use mcp_tools::mcp_tools;
pub use serve_mcp::serve_mcp;
