mod commands;
mod dispatch;
pub mod doctor;
mod format;
mod parse;
pub mod setup;

pub use commands::CliCommand;
pub use dispatch::run;
pub use format::print_servers;
pub use parse::take_server_flag;
