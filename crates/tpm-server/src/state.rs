use std::sync::Arc;

use crate::config::Config;
use crate::ssh::pool::SshPool;
use sea_orm::DatabaseConnection;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: DatabaseConnection,
    pub ssh_pool: Arc<SshPool>,
}
