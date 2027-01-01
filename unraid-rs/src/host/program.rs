//! Runs one of Unraid's own programs.
//!
//! Never through a shell: a fixed path, separate arguments, no input, an
//! environment of its own, and a limit on time and output.

use std::{path::Path, process::Stdio, time::Duration};

use tokio::{io::AsyncReadExt, process::Command, time::timeout};

use super::protocol::{ErrorCode, HostError};

/// Unraid's own scripts read `state/var.ini` from here.
const EMHTTP: &str = "/usr/local/emhttp";
const MAX_OUTPUT: u64 = 1024 * 1024;

pub(super) struct Output {
    pub success: bool,
    pub text: String,
}

/// `program` is always a constant: a full path, or a name on the fixed `PATH` below.
/// Callers check every argument against a list
/// they read from Unraid, or build it themselves.
pub(super) fn run(
    program: &'static str,
    args: &[&str],
    limit: Duration,
) -> Result<Output, HostError> {
    let failed = |what: &str| HostError::new(ErrorCode::Internal, format!("{program} {what}"));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| failed(&error.to_string()))?;
    runtime.block_on(async {
        let mut child = Command::new(program)
            .args(args)
            .env_clear()
            .env("PATH", "/usr/local/sbin:/usr/sbin:/usr/bin:/sbin:/bin")
            .env("LC_ALL", "C")
            .current_dir(if Path::new(EMHTTP).is_dir() {
                EMHTTP
            } else {
                "/"
            })
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| failed(&format!("couldn't start: {error}")))?;
        let mut text = Vec::new();
        let finished = timeout(limit, async {
            if let Some(stdout) = child.stdout.take() {
                stdout.take(MAX_OUTPUT).read_to_end(&mut text).await?;
            }
            child.wait().await
        })
        .await;
        match finished {
            Ok(Ok(status)) => Ok(Output {
                success: status.success(),
                text: String::from_utf8_lossy(&text).into_owned(),
            }),
            Ok(Err(error)) => Err(failed(&format!("failed: {error}"))),
            Err(_) => Err(failed("took too long and was stopped")),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_gets_its_arguments_as_they_are_and_a_time_limit() {
        let second = Duration::from_secs(1);
        let output = run("/bin/echo", &["a b", "$(id)", ";ls"], second).unwrap();
        assert!(output.success);
        assert_eq!(output.text, "a b $(id) ;ls\n");
        assert!(!run("/bin/false", &[], second).unwrap().success);
        assert!(run("/bin/sleep", &["9"], Duration::from_millis(50)).is_err());
        assert!(run("/no/such/program", &[], second).is_err());
    }
}
