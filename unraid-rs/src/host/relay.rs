//! `runraid host-relay`: what another server's SSH key runs on this box.
//!
//! It passes one request to the helper's socket and the answer back, and knows
//! nothing about either. The settings page ties the key to this command, run as
//! the MCP server's own user, so the helper lets it in like the local server and
//! makes every check it always makes.

use std::path::Path;

use anyhow::{Context, Result};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, copy, stdin, stdout};

use super::{client::connect_socket, helper::SOCKET};

pub async fn run() -> ! {
    let result = relay(SOCKET.as_ref(), 0, stdin(), stdout()).await;
    if let Err(error) = &result {
        eprintln!("{error:#}");
    }
    // Returning would wait for the read from stdin, which can't be cancelled.
    std::process::exit(i32::from(result.is_err()))
}

async fn relay(
    socket: &Path,
    helper_uid: u32,
    mut input: impl AsyncRead + Unpin + Send + 'static,
    mut output: impl AsyncWrite + Unpin,
) -> Result<()> {
    let stream = connect_socket(socket, helper_uid)
        .await
        .context("the host helper isn't running on this box")?;
    let (mut answer, mut request) = stream.into_split();
    tokio::spawn(async move { copy(&mut input, &mut request).await });
    copy(&mut answer, &mut output).await?;
    output.flush().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncBufReadExt, BufReader},
        net::UnixListener,
    };

    #[tokio::test]
    async fn it_ends_with_the_answer_while_the_other_side_keeps_talking() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("h.sock");
        let me = rustix::process::geteuid().as_raw();
        let (_open, input) = tokio::io::duplex(64);
        assert!(relay(&socket, me, input, Vec::new()).await.is_err());

        let listener = UnixListener::bind(&socket).unwrap();
        tokio::spawn(async move {
            let mut stream = BufReader::new(listener.accept().await.unwrap().0);
            let mut line = String::new();
            stream.read_line(&mut line).await.unwrap();
            stream
                .write_all(format!("got {line}").as_bytes())
                .await
                .unwrap();
        });
        let (mut theirs, input) = tokio::io::duplex(64);
        theirs.write_all(b"hello\n").await.unwrap();
        let mut output = Vec::new();
        relay(&socket, me, input, &mut output).await.unwrap();
        assert_eq!(output, b"got hello\n");
        // Only a socket that the helper's user opened counts.
        let (_open, input) = tokio::io::duplex(64);
        assert!(relay(&socket, me + 1, input, Vec::new()).await.is_err());
    }
}
