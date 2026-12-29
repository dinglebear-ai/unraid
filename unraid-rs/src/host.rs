//! The host helper: a small root process on the Unraid box that does the few
//! things the Unraid API can't.
//!
//! The MCP server faces the network, so it holds none of this power. It sends
//! one typed request at a time to the helper, and the helper decides:
//!
//! ```text
//! MCP client ── HTTP ── runraid serve ── local socket ── runraid host-helper
//!                       (own user)                       (root, no network)
//! ```
//!
//! Rules that hold for every feature added here:
//!
//! - A request is a value of [`protocol::HostRequest`]. There is no variant that
//!   carries a command, and none may carry a path.
//! - Names in a request are looked up in a list the helper reads from Unraid.
//! - The switches live in a root-only file ([`switches`]) that is read for every
//!   request. No request changes them.
//! - Only the MCP server's own user may talk to the socket ([`helper`]).
//!
//! [`protocol`] knows nothing about sockets, so the same requests can later
//! arrive another way, such as over SSH for a second box.

pub mod client;
pub mod protocol;

#[cfg(target_os = "linux")]
mod disk_usage;
#[cfg(target_os = "linux")]
pub mod helper;
#[cfg(target_os = "linux")]
mod storage;
#[cfg(target_os = "linux")]
mod switches;
#[cfg(target_os = "linux")]
mod walk;
