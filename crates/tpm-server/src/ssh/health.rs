use sea_orm::*;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Notify;
use tokio::time::{interval, Duration};
use tracing::{error, info, warn};

use crate::entities::host;
use crate::ssh::check_reachable;

pub struct HealthChecker {
    db: DatabaseConnection,
    key_path: PathBuf,
    notify: Arc<Notify>,
}

impl HealthChecker {
    pub fn new(db: DatabaseConnection, key_path: PathBuf) -> Self {
        Self {
            db,
            key_path,
            notify: Arc::new(Notify::new()),
        }
    }

    pub fn trigger(&self) {
        self.notify.notify_one();
    }

    pub async fn run(&self, interval_secs: u64) {
        let mut ticker = interval(Duration::from_secs(interval_secs));

        loop {
            tokio::select! {
                _ = ticker.tick() => {},
                _ = self.notify.notified() => {},
            }

            if let Err(e) = self.check_all_hosts().await {
                error!("health check failed: {}", e);
            }
        }
    }

    async fn check_all_hosts(&self) -> Result<(), DbErr> {
        let hosts = host::Entity::find()
            .filter(host::Column::Status.ne("deleted"))
            .all(&self.db)
            .await?;

        for h in hosts {
            let ip = match h.ip_address.as_deref() {
                Some(ip) if !ip.is_empty() => ip,
                _ => continue,
            };

            let port = match h.ssh_port {
                Some(v) => v as u16,
                None => 22,
            };
            let user = match h.ssh_user.as_deref() {
                Some(v) => v,
                None => "root",
            };
            let host_name = h.name.clone();

            match check_reachable(ip, port, user, &self.key_path).await {
                Ok(()) => {
                    if h.status == "unreachable" {
                        let mut active: host::ActiveModel = h.into();
                        active.status = Set("active".to_string());
                        active.updated_at = Set(chrono::Utc::now().into());
                        active.update(&self.db).await?;
                        info!(host = %host_name, "host is back online");
                    }
                }
                Err(e) => {
                    warn!(host = %host_name, error = %e, "host unreachable");
                    if h.status == "active" {
                        let mut active: host::ActiveModel = h.into();
                        active.status = Set("unreachable".to_string());
                        active.updated_at = Set(chrono::Utc::now().into());
                        active.update(&self.db).await?;
                    }
                }
            }
        }

        Ok(())
    }
}
