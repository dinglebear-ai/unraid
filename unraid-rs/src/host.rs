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
//! A server elsewhere comes in over SSH ([`ssh`]) with a key that can run one
//! command, `runraid host-relay`, which hands its request to the same socket as
//! the same user.
//!
//! Rules that hold for every feature added here:
//!
//! - A request is a value of [`protocol::HostRequest`]. There is no variant that
//!   carries a command, and none may carry a path.
//! - Names in a request are looked up in a list the helper reads from Unraid.
//! - The switches live in a root-only file ([`switches`]) that is read for every
//!   request. No request changes them.
//! - Only the MCP server's own user may talk to the socket ([`helper`]).

pub mod client;
pub mod protocol;
pub mod ssh;

#[cfg(target_os = "linux")]
mod app_backup;
#[cfg(target_os = "linux")]
mod cleanup;
#[cfg(target_os = "linux")]
mod config_files;
#[cfg(target_os = "linux")]
mod disk_usage;
#[cfg(target_os = "linux")]
mod docker;
#[cfg(target_os = "linux")]
mod folders;
#[cfg(target_os = "linux")]
pub mod helper;
#[cfg(target_os = "linux")]
mod maintenance;
#[cfg(target_os = "linux")]
mod new_share;
#[cfg(target_os = "linux")]
mod program;
#[cfg(target_os = "linux")]
pub mod relay;
#[cfg(target_os = "linux")]
mod security_check;
#[cfg(target_os = "linux")]
mod snapshots;
#[cfg(target_os = "linux")]
mod storage;
#[cfg(target_os = "linux")]
mod switches;
#[cfg(target_os = "linux")]
mod tasks;
#[cfg(target_os = "linux")]
mod upgrade_facts;
#[cfg(target_os = "linux")]
mod user_scripts;
#[cfg(target_os = "linux")]
mod walk;
