use sea_orm::*;
use std::collections::HashSet;
use tracing::info;

use crate::cas::{CasStore, GcResult};
use crate::entities::package;

#[derive(Debug, thiserror::Error)]
pub enum GcError {
    #[error("database error: {0}")]
    Database(#[from] DbErr),
    #[error("CAS error: {0}")]
    Cas(#[from] crate::cas::CasError),
}

/// Run CAS garbage collection: remove blobs not referenced by any package.
pub async fn run_gc(db: &DatabaseConnection, cas: &CasStore) -> Result<GcResult, GcError> {
    let mut referenced = HashSet::new();
    let mut stream = package::Entity::find()
        .select_only()
        .column(package::Column::ContentHash)
        .into_json()
        .stream(db)
        .await?;

    use futures_util::StreamExt;
    while let Some(row) = stream.next().await {
        if let Ok(json) = row {
            if let Some(hash) = json.get("content_hash").and_then(|v| v.as_str()) {
                referenced.insert(hash.to_string());
            }
        }
    }

    info!(referenced_count = referenced.len(), "running CAS garbage collection");

    let result = cas.gc(&referenced)?;

    info!(
        removed = result.removed,
        kept = result.kept,
        "CAS garbage collection complete"
    );

    Ok(result)
}
