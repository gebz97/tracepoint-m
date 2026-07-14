use sea_orm::*;
use tracing::info;

use crate::config::Config;

pub async fn create_pool(config: &Config) -> Result<DatabaseConnection, DbErr> {
    let url = config.database_url();

    let db = Database::connect(&url).await?;

    info!("database connected to {}:{}", config.database.host, config.database.port);

    Ok(db)
}

pub async fn health_check(db: &DatabaseConnection) -> Result<(), DbErr> {
    db.execute_unprepared("SELECT 1").await?;
    Ok(())
}
