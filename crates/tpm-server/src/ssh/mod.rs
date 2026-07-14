pub mod fact_refresher;
pub mod facts;
pub mod health;
pub mod pool;
pub mod repo_deploy;

use russh::client::{Config, Handler};
use russh::keys::{PrivateKeyWithHashAlg, load_secret_key};
use russh::ChannelMsg;
use std::path::Path;
use std::sync::Arc;

#[derive(Debug)]
pub struct ExecResult {
    pub exit_status: Option<u32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

#[derive(Debug)]
pub enum SshError {
    Russh(russh::Error),
    Connection(String),
    Authentication(String),
    Command(String),
}

impl From<russh::Error> for SshError {
    fn from(e: russh::Error) -> Self {
        SshError::Russh(e)
    }
}

impl std::fmt::Display for SshError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SshError::Russh(e) => write!(f, "SSH error: {}", e),
            SshError::Connection(e) => write!(f, "SSH connection failed: {}", e),
            SshError::Authentication(e) => write!(f, "SSH authentication failed: {}", e),
            SshError::Command(e) => write!(f, "SSH command failed: {}", e),
        }
    }
}

impl std::error::Error for SshError {}

impl From<SshError> for crate::error::AppError {
    fn from(e: SshError) -> Self {
        crate::error::AppError::Internal(e.to_string())
    }
}

struct IgnoreHostKey;

impl Handler for IgnoreHostKey {
    type Error = SshError;

    #[allow(clippy::manual_async_fn)]
    fn check_server_key(
        &mut self,
        _server_public_key: &russh::keys::PublicKey,
    ) -> impl std::future::Future<Output = Result<bool, Self::Error>> + Send {
        async { Ok(true) }
    }
}

pub async fn exec(
    host: &str,
    port: u16,
    user: &str,
    key_path: &Path,
    command: &str,
) -> Result<ExecResult, SshError> {
    let key = load_secret_key(key_path, None)
        .map_err(|e| SshError::Authentication(e.to_string()))?;

    let config = Arc::new(Config::default());
    let addr = format!("{}:{}", host, port);

    let mut handle = russh::client::connect(config, addr.as_str(), IgnoreHostKey)
        .await
        .map_err(|e| SshError::Connection(e.to_string()))?;

    let key_with_alg = PrivateKeyWithHashAlg::new(Arc::new(key), None);
    let auth_result = handle
        .authenticate_publickey(user, key_with_alg)
        .await
        .map_err(|e| SshError::Authentication(e.to_string()))?;

    if !auth_result.success() {
        return Err(SshError::Authentication(
            "public key authentication rejected".to_string(),
        ));
    }

    let mut channel = handle
        .channel_open_session()
        .await
        .map_err(|e| SshError::Command(e.to_string()))?;

    channel
        .exec(true, command.as_bytes())
        .await
        .map_err(|e| SshError::Command(e.to_string()))?;

    let mut result = ExecResult {
        exit_status: None,
        stdout: Vec::new(),
        stderr: Vec::new(),
    };

    while let Some(msg) = channel.wait().await {
        match msg {
            ChannelMsg::Data { data } => result.stdout.extend_from_slice(&data),
            ChannelMsg::ExtendedData { data, .. } => result.stderr.extend_from_slice(&data),
            ChannelMsg::ExitStatus { exit_status } => result.exit_status = Some(exit_status),
            ChannelMsg::Close => break,
            _ => {}
        }
    }

    Ok(result)
}

pub async fn check_reachable(
    host: &str,
    port: u16,
    user: &str,
    key_path: &Path,
) -> Result<(), SshError> {
    let result = exec(host, port, user, key_path, "echo ok").await?;
    match result.exit_status {
        Some(0) => Ok(()),
        Some(code) => Err(SshError::Command(format!(
            "health check returned exit code {}",
            code
        ))),
        None => Err(SshError::Command(
            "health check terminated by signal".to_string(),
        )),
    }
}
