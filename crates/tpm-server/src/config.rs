use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub database: DatabaseConfig,
    pub server: ServerConfig,
    pub content_store: ContentStoreConfig,
    pub ssh: SshConfig,
    pub openbao: OpenBaoConfig,
    pub hosts: HostsConfig,
    pub tasks: TasksConfig,
    pub errata: ErrataConfig,
    pub webhook: WebhookConfig,
}

#[derive(Debug, Deserialize)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub name: String,
    pub user: String,
    pub password: String,
    pub pool: PoolConfig,
}

#[derive(Debug, Deserialize)]
pub struct PoolConfig {
    pub max_connections: u32,
    pub min_connections: u32,
    pub idle_timeout: String,
}

#[derive(Debug, Deserialize)]
pub struct ServerConfig {
    pub listen: String,
}

#[derive(Debug, Deserialize)]
pub struct ContentStoreConfig {
    pub path: String,
    pub max_blob_size: String,
}

#[derive(Debug, Deserialize)]
pub struct SshConfig {
    pub key_path: String,
    pub pool_size: u32,
    pub timeout: String,
}

#[derive(Debug, Deserialize)]
pub struct OpenBaoConfig {
    pub address: String,
    pub token: String,
}

#[derive(Debug, Deserialize)]
pub struct HostsConfig {
    pub fact_refresh_interval: String,
    pub unreachable_threshold: u32,
}

#[derive(Debug, Deserialize)]
pub struct TasksConfig {
    pub fast_workers: u32,
    pub slow_workers: u32,
    pub default_timeout: String,
}

#[derive(Debug, Deserialize)]
pub struct ErrataConfig {
    pub sources: Vec<ErrataSourceConfig>,
}

#[derive(Debug, Deserialize)]
pub struct ErrataSourceConfig {
    #[serde(rename = "type")]
    pub source_type: String,
    pub url: String,
    pub interval: String,
}

#[derive(Debug, Deserialize)]
pub struct WebhookConfig {
    pub url: String,
    pub secret: String,
}

impl Config {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, Box<dyn std::error::Error>> {
        let path = path.as_ref();
        let contents = std::fs::read_to_string(path)?;
        let mut config: Config = serde_yaml::from_str(&contents)?;

        let base = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
        config.resolve_paths(&base);

        Ok(config)
    }

    fn resolve_paths(&mut self, base: &Path) {
        if !Path::new(&self.content_store.path).is_absolute() {
            self.content_store.path = base
                .join(&self.content_store.path)
                .to_string_lossy()
                .to_string();
        }
        if !Path::new(&self.ssh.key_path).is_absolute() {
            self.ssh.key_path = base
                .join(&self.ssh.key_path)
                .to_string_lossy()
                .to_string();
        }
    }

    pub fn database_url(&self) -> String {
        format!(
            "postgres://{}:{}@{}:{}/{}",
            self.database.user, self.database.password, self.database.host, self.database.port, self.database.name
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_yaml() -> &'static str {
        r#"
database:
  host: localhost
  port: 5432
  name: tpm
  user: tpm
  password: secret
  pool:
    max_connections: 10
    min_connections: 1
    idle_timeout: "300s"
server:
  listen: "0.0.0.0:8080"
content_store:
  path: data/cas
  max_blob_size: "100mb"
ssh:
  key_path: config/ssh_host_key
  pool_size: 20
  timeout: "30s"
openbao:
  address: "https://localhost:8200"
  token: root-token
hosts:
  fact_refresh_interval: "1h"
  unreachable_threshold: 3
tasks:
  fast_workers: 4
  slow_workers: 2
  default_timeout: "60s"
errata:
  sources:
    - type: oval
      url: "https://example.com/oval"
      interval: "6h"
webhook:
  url: "https://example.com/hook"
  secret: webhook-secret
"#
    }

    #[test]
    fn test_load_valid_config() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("config.yaml");
        std::fs::write(&path, sample_yaml())?;

        let config = Config::load(&path)?;

        assert_eq!(config.database.host, "localhost");
        assert_eq!(config.database.port, 5432);
        assert_eq!(config.database.name, "tpm");
        assert_eq!(config.database.user, "tpm");
        assert_eq!(config.database.password, "secret");
        assert_eq!(config.database.pool.max_connections, 10);
        assert_eq!(config.server.listen, "0.0.0.0:8080");

        let exe_base = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
        assert_eq!(config.content_store.path, exe_base.join("data/cas").to_string_lossy().to_string());
        assert_eq!(config.ssh.key_path, exe_base.join("config/ssh_host_key").to_string_lossy().to_string());
        assert_eq!(config.ssh.pool_size, 20);
        assert_eq!(config.hosts.unreachable_threshold, 3);
        assert_eq!(config.tasks.fast_workers, 4);
        assert_eq!(config.errata.sources.len(), 1);
        assert_eq!(config.errata.sources[0].source_type, "oval");
        Ok(())
    }

    #[test]
    fn test_database_url() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("config.yaml");
        std::fs::write(&path, sample_yaml())?;

        let config = Config::load(&path)?;
        let url = config.database_url();
        assert_eq!(url, "postgres://tpm:secret@localhost:5432/tpm");
        Ok(())
    }

    #[test]
    fn test_load_missing_file() {
        let result = Config::load("/nonexistent/path/config.yaml");
        assert!(result.is_err());
    }

    #[test]
    fn test_load_invalid_yaml() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("config.yaml");
        std::fs::write(&path, "{{invalid yaml::")?;

        let result = Config::load(&path);
        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn test_load_missing_required_field() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("config.yaml");
        std::fs::write(&path, "database:\n  host: localhost\n")?;

        let result = Config::load(&path);
        assert!(result.is_err());
        Ok(())
    }
}
