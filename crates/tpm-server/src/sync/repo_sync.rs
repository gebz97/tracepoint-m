use sea_orm::*;
use std::io::Read as _;
use tracing::{info, warn};
use uuid::Uuid;

use crate::cas::CasStore;
use crate::entities::{package, repo, repo_packages};
use crate::sync::metadata::{self, PackageRecord};

#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error("database error: {0}")]
    Database(#[from] DbErr),
    #[error("CAS error: {0}")]
    Cas(#[from] crate::cas::CasError),
    #[error("metadata error: {0}")]
    Metadata(#[from] metadata::MetadataError),
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("UTF-8 error: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error("repo not found: {0}")]
    RepoNotFound(String),
    #[error("unsupported repo type: {0}")]
    UnsupportedRepoType(String),
    #[error("sync already in progress")]
    AlreadySyncing,
}

#[derive(Debug, Clone)]
pub struct RepoSyncer {
    cas: CasStore,
    http_client: reqwest::Client,
}

impl RepoSyncer {
    pub fn new(cas: CasStore) -> Result<Self, SyncError> {
        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(300))
            .build()
            .map_err(SyncError::Http)?;

        Ok(Self {
            cas,
            http_client,
        })
    }

    /// Sync a repository: fetch metadata, parse packages, store in CAS, link to DB.
    pub async fn sync_repo(
        &self,
        db: &DatabaseConnection,
        repo_id: Uuid,
    ) -> Result<SyncResult, SyncError> {
        // Load the repo
        let repo_model = repo::Entity::find_by_id(repo_id)
            .one(db)
            .await?
            .ok_or_else(|| SyncError::RepoNotFound(repo_id.to_string()))?;

        // Check if already syncing
        if repo_model.sync_status == "syncing" {
            return Err(SyncError::AlreadySyncing);
        }

        let repo_url = repo_model.url.clone();
        let repo_type = repo_model.repo_type.clone();

        // Mark as syncing
        let now = chrono::Utc::now();
        let mut active: repo::ActiveModel = repo_model.into();
        active.sync_status = Set("syncing".to_string());
        active.updated_at = Set(now.into());
        active.update(db).await?;

        info!(repo_id = %repo_id, url = %repo_url, "starting repo sync");

        // Fetch and parse metadata based on repo type
        let result = match repo_type.as_str() {
            "rpm" => self.sync_rpm_repo(db, repo_id, &repo_url).await?,
            t => {
                warn!(repo_type = t, "unsupported repo type, skipping");
                SyncResult {
                    packages_added: 0,
                    packages_updated: 0,
                    bytes_stored: 0,
                }
            }
        };

        // Mark as synced
        let now = chrono::Utc::now();
        let mut active: repo::ActiveModel = repo::Entity::find_by_id(repo_id)
            .one(db)
            .await?
            .ok_or_else(|| SyncError::RepoNotFound(repo_id.to_string()))?
            .into();
        active.sync_status = Set("synced".to_string());
        active.last_synced_at = Set(Some(now.into()));
        active.package_count = Set(result.packages_added as i32 + result.packages_updated as i32);
        active.updated_at = Set(now.into());
        active.update(db).await?;

        info!(
            repo_id = %repo_id,
            packages_added = result.packages_added,
            packages_updated = result.packages_updated,
            "repo sync complete"
        );

        Ok(result)
    }

    async fn sync_rpm_repo(
        &self,
        db: &DatabaseConnection,
        repo_id: Uuid,
        repo_url: &str,
    ) -> Result<SyncResult, SyncError> {
        let mut packages_added = 0u64;
        let mut packages_updated = 0u64;

        let base = repo_url.trim_end_matches('/');

        // Fetch repodata/repomd.xml to find primary.xml location
        let repomd_url = format!("{}/repodata/repomd.xml", base);
        let repomd_resp = self.http_client.get(&repomd_url).send().await?;
        let repomd_xml = repomd_resp.text().await?;

        let primary_location = match metadata::parse_repomd_primary_location(&repomd_xml) {
            Some(v) => v,
            None => "repodata/primary.xml.gz".to_string(),
        };

        let primary_url = format!("{}/{}", base, primary_location);
        info!(url = %primary_url, "fetching primary metadata");

        let primary_resp = self.http_client.get(&primary_url).send().await?;
        let primary_bytes = primary_resp.bytes().await?;

        // Decompress if gzipped
        let primary_xml = if primary_location.ends_with(".gz") {
            let mut decoder = flate2::read::GzDecoder::new(&primary_bytes[..]);
            let mut xml = String::new();
            decoder.read_to_string(&mut xml)?;
            xml
        } else {
            String::from_utf8(primary_bytes.to_vec())?
        };

        let records = metadata::parse_primary_xml(primary_xml.as_bytes())?;
        info!(count = records.len(), "parsed packages from metadata");

        for record in &records {
            let action = self.upsert_package(db, repo_id, record).await?;
            match action {
                PackageAction::Added => packages_added += 1,
                PackageAction::Updated => packages_updated += 1,
                PackageAction::Unchanged => {}
            }
        }

        Ok(SyncResult {
            packages_added,
            packages_updated,
            bytes_stored: 0,
        })
    }

    async fn upsert_package(
        &self,
        db: &DatabaseConnection,
        repo_id: Uuid,
        record: &PackageRecord,
    ) -> Result<PackageAction, SyncError> {
        let existing = package::Entity::find()
            .filter(package::Column::Name.eq(&record.name))
            .filter(package::Column::Version.eq(&record.version))
            .filter(package::Column::Release.eq(record.release.as_deref()))
            .filter(package::Column::Epoch.eq(record.epoch.as_deref()))
            .filter(package::Column::Arch.eq(record.arch.as_deref()))
            .filter(package::Column::PkgType.eq("rpm"))
            .one(db)
            .await?;

        if let Some(existing_pkg) = existing {
            let link_exists = repo_packages::Entity::find()
                .filter(repo_packages::Column::RepoId.eq(repo_id))
                .filter(repo_packages::Column::PackageId.eq(existing_pkg.id))
                .one(db)
                .await?;

            if link_exists.is_none() {
                let link = repo_packages::ActiveModel {
                    id: Set(Uuid::new_v4()),
                    repo_id: Set(repo_id),
                    package_id: Set(existing_pkg.id),
                };
                link.insert(db).await?;
                return Ok(PackageAction::Updated);
            }
            return Ok(PackageAction::Unchanged);
        }

        // Synthetic content for CAS — real impl fetches the actual RPM
        let content = format!(
            "{}-{}-{}.{}:{}",
            record.name,
            record.version,
            match record.release.as_deref() { Some(v) => v, None => "0" },
            match record.arch.as_deref() { Some(v) => v, None => "noarch" },
            match record.epoch.as_deref() { Some(v) => v, None => "0" }
        );
        let content_hash = self.cas.put(content.as_bytes())?;

        let pkg = package::ActiveModel {
            id: Set(Uuid::new_v4()),
            name: Set(record.name.clone()),
            version: Set(record.version.clone()),
            release: Set(record.release.clone()),
            epoch: Set(record.epoch.clone()),
            arch: Set(record.arch.clone()),
            pkg_type: Set("rpm".to_string()),
            size_bytes: Set(record.size_bytes),
            content_hash: Set(content_hash),
            summary: Set(record.summary.clone()),
            description: Set(record.description.clone()),
            created_at: Set(chrono::Utc::now().into()),
        };

        let pkg_model = pkg.insert(db).await?;

        let link = repo_packages::ActiveModel {
            id: Set(Uuid::new_v4()),
            repo_id: Set(repo_id),
            package_id: Set(pkg_model.id),
        };
        link.insert(db).await?;

        Ok(PackageAction::Added)
    }
}

#[derive(Debug)]
pub struct SyncResult {
    pub packages_added: u64,
    pub packages_updated: u64,
    pub bytes_stored: u64,
}

#[derive(Debug)]
enum PackageAction {
    Added,
    Updated,
    Unchanged,
}
