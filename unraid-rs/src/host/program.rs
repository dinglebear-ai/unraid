//! Runs one of Unraid's own programs.
//!
//! Never through a shell: a fixed path, separate arguments, no input, an
//! environment of its own, and a limit on time and output.

use std::{fs::File, io::Read, os::fd::OwnedFd, path::Path, process::Stdio, time::Duration};

use tokio::{io::AsyncReadExt, process::Command, time::timeout};

use super::{
    folders::path_of,
    protocol::{ErrorCode, HostError},
};

/// Unraid's own scripts read `state/var.ini` from here.
const EMHTTP: &str = "/usr/local/emhttp";
const SEARCH_PATH: &str = "/usr/local/sbin:/usr/sbin:/usr/bin:/sbin:/bin";
const MAX_OUTPUT: u64 = 1024 * 1024;

pub(super) struct Output {
    pub success: bool,
    pub text: String,
}

/// `program` is always a constant: a full path, or a name on [`SEARCH_PATH`].
/// Callers check every argument against a list they read from Unraid, or build
/// it themselves.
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
            .env("PATH", SEARCH_PATH)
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

/// Run a program in an open folder, with files as its input and output, for as
/// long as `go_on` allows. Returns what it printed, if that didn't go to a file.
pub(super) fn run_long(
    program: &'static str,
    args: &[&str],
    folder: &OwnedFd,
    input: Option<File>,
    output: Option<File>,
    go_on: &dyn Fn() -> Result<(), HostError>,
) -> Result<String, HostError> {
    let failed = |what: String| HostError::new(ErrorCode::Unavailable, format!("{program} {what}"));
    let mut child = std::process::Command::new(program)
        .args(args)
        .env_clear()
        .env("PATH", SEARCH_PATH)
        .env("LC_ALL", "C")
        .current_dir(path_of(folder))
        .stdin(input.map_or_else(Stdio::null, Stdio::from))
        .stdout(output.map_or_else(Stdio::piped, Stdio::from))
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| failed(format!("couldn't start: {error}")))?;
    // Read on the side, so a program with much to say never waits for a reader.
    let printed = child.stdout.take().map(read_aside);
    let complaints = child.stderr.take().map(read_aside);
    let ended = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => {}
            Err(error) => break Err(failed(error.to_string())),
        }
        if let Err(stop) = go_on() {
            break Err(stop);
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    if ended.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    let text = |reader: Option<std::thread::JoinHandle<String>>| {
        reader
            .and_then(|reader| reader.join().ok())
            .unwrap_or_default()
    };
    let (printed, complaints) = (text(printed), text(complaints));
    if ended?.success() {
        return Ok(printed);
    }
    let first: String = complaints.chars().take(300).collect();
    Err(failed(format!("failed: {}", first.trim())))
}

/// Keep the start of a stream and read the rest away.
fn read_aside(mut stream: impl Read + Send + 'static) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let _ = stream.by_ref().take(64 * 1024).read_to_end(&mut kept);
        let _ = std::io::copy(&mut stream, &mut std::io::sink());
        String::from_utf8_lossy(&kept).into_owned()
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
