use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

use super::{exec, ExecResult, SshError};

#[derive(Clone, Debug, Hash, Eq, PartialEq)]
struct ConnKey {
    host: String,
    port: u16,
    user: String,
}

pub struct SshPool {
    key_path: PathBuf,
    connections: RwLock<HashMap<ConnKey, ()>>,
    max_size: usize,
}

impl SshPool {
    pub fn new(key_path: PathBuf, max_size: usize) -> Self {
        Self {
            key_path,
            connections: RwLock::new(HashMap::new()),
            max_size,
        }
    }

    pub async fn exec(
        &self,
        host: &str,
        port: u16,
        user: &str,
        command: &str,
    ) -> Result<ExecResult, SshError> {
        {
            let conns = self.connections.read().await;
            let key = ConnKey {
                host: host.to_string(),
                port,
                user: user.to_string(),
            };
            if conns.contains_key(&key) {
                drop(conns);
            }
        }

        let result = exec(
            host,
            port,
            user,
            self.key_path.to_string_lossy().as_ref(),
            command,
        )
        .await;

        match &result {
            Ok(_) => {
                let mut conns = self.connections.write().await;
                if conns.len() < self.max_size {
                    let key = ConnKey {
                        host: host.to_string(),
                        port,
                        user: user.to_string(),
                    };
                    conns.insert(key, ());
                }
            }
            Err(_) => {
                let mut conns = self.connections.write().await;
                let key = ConnKey {
                    host: host.to_string(),
                    port,
                    user: user.to_string(),
                };
                conns.remove(&key);
            }
        }

        result
    }

    pub async fn ping(
        &self,
        host: &str,
        port: u16,
        user: &str,
    ) -> Result<(), SshError> {
        let result = self.exec(host, port, user, "echo ok").await?;
        if result.exit_status == Some(0) {
            Ok(())
        } else {
            Err(SshError::Command(format!(
                "ping failed with exit status {:?}",
                result.exit_status
            )))
        }
    }

    pub async fn remove(&self, host: &str, port: u16, user: &str) {
        let mut conns = self.connections.write().await;
        conns.remove(&ConnKey {
            host: host.to_string(),
            port,
            user: user.to_string(),
        });
    }

    pub async fn clear(&self) {
        let mut conns = self.connections.write().await;
        conns.clear();
    }
}
