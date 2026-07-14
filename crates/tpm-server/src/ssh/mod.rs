pub mod pool;

use std::sync::Arc;

use russh::client::{Config, Handler, Msg, Session};
use russh::ChannelId;
use russh_keys::key::PrivateKey;
use tokio::sync::mpsc;

#[derive(Debug)]
pub struct ExecResult {
    pub exit_status: Option<u32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

#[derive(Debug)]
pub enum SshError {
    Connection(String),
    Authentication(String),
    Command(String),
}

impl std::fmt::Display for SshError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SshError::Connection(e) => write!(f, "SSH connection failed: {}", e),
            SshError::Authentication(e) => write!(f, "SSH authentication failed: {}", e),
            SshError::Command(e) => write!(f, "SSH command failed: {}", e),
        }
    }
}

impl std::error::Error for SshError {}

enum ChannelMsg {
    Data(Vec<u8>),
    ExtendedData(Vec<u8>),
    ExitStatus(u32),
    Close,
}

struct ExecHandler {
    tx: mpsc::UnboundedSender<ChannelMsg>,
}

impl Handler for ExecHandler {
    type Error = SshError;

    fn check_server_key(
        &mut self,
        _server_public_key: &russh::keys::PublicKey,
    ) -> impl std::future::Future<Output = Result<bool, Self::Error>> + Send {
        async { Ok(true) }
    }

    fn data(
        &mut self,
        _channel: ChannelId,
        data: &[u8],
        _session: &mut Session,
    ) -> impl std::future::Future<Output = Result<(), Self::Error>> + Send {
        let _ = self.tx.send(ChannelMsg::Data(data.to_vec()));
        async { Ok(()) }
    }

    fn extended_data(
        &mut self,
        _channel: ChannelId,
        _ext: u32,
        data: &[u8],
        _session: &mut Session,
    ) -> impl std::future::Future<Output = Result<(), Self::Error>> + Send {
        let _ = self.tx.send(ChannelMsg::ExtendedData(data.to_vec()));
        async { Ok(()) }
    }

    fn exit_status(
        &mut self,
        _channel: ChannelId,
        exit_status: u32,
        _session: &mut Session,
    ) -> impl std::future::Future<Output = Result<(), Self::Error>> + Send {
        let _ = self.tx.send(ChannelMsg::ExitStatus(exit_status));
        async { Ok(()) }
    }

    fn channel_close(
        &mut self,
        _channel: ChannelId,
        _session: &mut Session,
    ) -> impl std::future::Future<Output = Result<(), Self::Error>> + Send {
        let _ = self.tx.send(ChannelMsg::Close);
        async { Ok(()) }
    }
}

pub async fn exec(
    host: &str,
    port: u16,
    user: &str,
    key_path: &str,
    command: &str,
) -> Result<ExecResult, SshError> {
    let key = russh_keys::load_secret_key(key_path, None)
        .map_err(|e| SshError::Authentication(e.to_string()))?;

    let config = Arc::new(Config::default());
    let (tx, mut rx) = mpsc::unbounded_channel();

    let handler = ExecHandler { tx };

    let addr = format!("{}:{}", host, port);
    let mut handle = russh::client::connect(config, addr.as_str(), handler)
        .await
        .map_err(|e| SshError::Connection(e.to_string()))?;

    let auth_result = handle
        .authenticate_publickey(user, PrivateKey::new(key, None))
        .await
        .map_err(|e| SshError::Authentication(e.to_string()))?;

    if !auth_result.success() {
        return Err(SshError::Authentication(
            "public key authentication rejected".to_string(),
        ));
    }

    let mut session = handle.new_session();
    let channel = session
        .channel_open_session()
        .map_err(|e| SshError::Command(e.to_string()))?;

    session
        .exec(channel, true, command.as_bytes())
        .map_err(|e| SshError::Command(e.to_string()))?;

    session
        .eof(channel)
        .map_err(|e| SshError::Command(e.to_string()))?;

    let mut result = ExecResult {
        exit_status: None,
        stdout: Vec::new(),
        stderr: Vec::new(),
    };

    while let Some(msg) = rx.recv().await {
        match msg {
            ChannelMsg::Data(d) => result.stdout.extend_from_slice(&d),
            ChannelMsg::ExtendedData(d) => result.stderr.extend_from_slice(&d),
            ChannelMsg::ExitStatus(s) => result.exit_status = Some(s),
            ChannelMsg::Close => break,
        }
    }

    Ok(result)
}
