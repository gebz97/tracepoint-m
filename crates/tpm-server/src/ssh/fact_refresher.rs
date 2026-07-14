use sea_orm::*;
use std::path::PathBuf;
use tokio::time::{interval, Duration};
use tracing::{error, info, warn};

use crate::entities::host;
use crate::ssh::facts;

pub struct FactRefresher {
    db: DatabaseConnection,
    key_path: PathBuf,
}

impl FactRefresher {
    pub fn new(db: DatabaseConnection, key_path: PathBuf) -> Self {
        Self { db, key_path }
    }

    pub async fn run(&self, interval_secs: u64) {
        let mut ticker = interval(Duration::from_secs(interval_secs));

        loop {
            ticker.tick().await;

            if let Err(e) = self.refresh_all().await {
                error!("fact refresh failed: {}", e);
            }
        }
    }

    async fn refresh_all(&self) -> Result<(), DbErr> {
        let hosts = host::Entity::find()
            .filter(host::Column::Status.eq("active"))
            .all(&self.db)
            .await?;

        for h in &hosts {
            match h.ip_address.as_deref() {
                Some(ip) if !ip.is_empty() => {}
                _ => continue,
            }

            let host_id = h.id;
            let host_name = h.name.clone();

            match facts::collect_facts(h, &self.key_path).await {
                Ok(collected) => {
                    if let Err(e) = facts::store_facts(&self.db, host_id, &collected).await {
                        warn!(host = %host_name, error = %e, "failed to store facts");
                    } else {
                        info!(host = %host_name, "facts refreshed");
                    }
                }
                Err(e) => {
                    warn!(host = %host_name, error = %e, "failed to collect facts");
                }
            }
        }

        Ok(())
    }
}
