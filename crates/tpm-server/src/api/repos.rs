use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use sea_orm::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::Paginated;
use crate::entities::{package, repo, repo_packages};
use crate::error::AppError;
use crate::state::AppState;
use crate::sync::RepoSyncer;

#[derive(Debug, Deserialize)]
pub struct CreateRepo {
    pub name: String,
    pub url: String,
    pub repo_type: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateRepo {
    pub name: Option<String>,
    pub url: Option<String>,
    pub repo_type: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RepoResponse {
    pub id: Uuid,
    pub name: String,
    pub url: String,
    pub repo_type: String,
    pub sync_status: String,
    pub last_synced_at: Option<String>,
    pub package_count: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl From<repo::Model> for RepoResponse {
    fn from(m: repo::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            url: m.url,
            repo_type: m.repo_type,
            sync_status: m.sync_status,
            last_synced_at: m.last_synced_at.map(|t| t.to_rfc3339()),
            package_count: m.package_count,
            created_at: m.created_at.to_rfc3339(),
            updated_at: m.updated_at.to_rfc3339(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PackageSummary {
    pub id: Uuid,
    pub name: String,
    pub version: String,
    pub release: Option<String>,
    pub epoch: Option<String>,
    pub arch: Option<String>,
    pub pkg_type: String,
    pub size_bytes: i64,
    pub content_hash: String,
    pub summary: Option<String>,
}

impl From<package::Model> for PackageSummary {
    fn from(m: package::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            version: m.version,
            release: m.release,
            epoch: m.epoch,
            arch: m.arch,
            pkg_type: m.pkg_type,
            size_bytes: m.size_bytes,
            content_hash: m.content_hash,
            summary: m.summary,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListParams {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
    pub search: Option<String>,
}

pub async fn list(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<ListParams>,
) -> Result<Json<Paginated<RepoResponse>>, AppError> {
    let page = match params.page { Some(v) => v, None => 1 }.max(1);
    let per_page = match params.per_page { Some(v) => v, None => 50 }.min(200);
    let offset = (page - 1) * per_page;

    let mut select = repo::Entity::find();

    if let Some(ref search) = params.search {
        select = select.filter(repo::Column::Name.contains(search));
    }

    let total_count = select.clone().count(&state.db).await?;
    let items = select
        .order_by_desc(repo::Column::CreatedAt)
        .offset(offset)
        .limit(per_page)
        .all(&state.db)
        .await?
        .into_iter()
        .map(RepoResponse::from)
        .collect();

    Ok(Json(Paginated {
        items,
        total_count,
        page,
        per_page,
    }))
}

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<RepoResponse>, AppError> {
    let repo = repo::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(RepoResponse::from(repo)))
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateRepo>,
) -> Result<(StatusCode, Json<RepoResponse>), AppError> {
    let now = chrono::Utc::now();
    let model = repo::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(input.name),
        url: Set(input.url),
        repo_type: Set(match input.repo_type { Some(v) => v, None => "rpm".to_string() }),
        sync_status: Set("pending".to_string()),
        last_synced_at: Set(None),
        package_count: Set(0),
        created_at: Set(now.into()),
        updated_at: Set(now.into()),
    };

    let result = model.insert(&state.db).await?;
    Ok((StatusCode::CREATED, Json(RepoResponse::from(result))))
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateRepo>,
) -> Result<Json<RepoResponse>, AppError> {
    let mut active: repo::ActiveModel = repo::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?
        .into();

    if let Some(v) = input.name {
        active.name = Set(v);
    }
    if let Some(v) = input.url {
        active.url = Set(v);
    }
    if let Some(v) = input.repo_type {
        active.repo_type = Set(v);
    }

    active.updated_at = Set(chrono::Utc::now().into());

    let result = active.update(&state.db).await?;
    Ok(Json(RepoResponse::from(result)))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = repo::Entity::delete_by_id(id).exec(&state.db).await?;

    if result.rows_affected == 0 {
        return Err(AppError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_packages(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    axum::extract::Query(params): axum::extract::Query<ListParams>,
) -> Result<Json<Paginated<PackageSummary>>, AppError> {
    let page = match params.page { Some(v) => v, None => 1 }.max(1);
    let per_page = match params.per_page { Some(v) => v, None => 50 }.min(200);
    let offset = (page - 1) * per_page;

    repo::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    let mut select = package::Entity::find()
        .inner_join(repo_packages::Entity)
        .filter(repo_packages::Column::RepoId.eq(id));

    if let Some(ref search) = params.search {
        select = select.filter(package::Column::Name.contains(search));
    }

    let total_count = select.clone().count(&state.db).await?;
    let items = select
        .order_by_asc(package::Column::Name)
        .offset(offset)
        .limit(per_page)
        .all(&state.db)
        .await?
        .into_iter()
        .map(PackageSummary::from)
        .collect();

    Ok(Json(Paginated {
        items,
        total_count,
        page,
        per_page,
    }))
}

#[derive(Debug, Serialize)]
pub struct SyncResponse {
    pub packages_added: u64,
    pub packages_updated: u64,
}

pub async fn sync(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<SyncResponse>, AppError> {
    let cas = crate::cas::CasStore::new(
        state.config.content_store_path(),
        parse_size(&state.config.content_store.max_blob_size),
    );
    let syncer = RepoSyncer::new(cas).map_err(|e| AppError::Internal(e.to_string()))?;
    let result = syncer.sync_repo(&state.db, id).await.map_err(|e| {
        tracing::error!(error = %e, repo_id = %id, "repo sync failed");
        AppError::Internal(e.to_string())
    })?;

    Ok(Json(SyncResponse {
        packages_added: result.packages_added,
        packages_updated: result.packages_updated,
    }))
}

fn parse_size(s: &str) -> u64 {
    let s = s.trim().to_lowercase();
    if let Some(n) = s.strip_suffix("gb") {
        (match n.trim().parse::<u64>() { Ok(v) => v, Err(_) => 1 }) * 1024 * 1024 * 1024
    } else if let Some(n) = s.strip_suffix("mb") {
        (match n.trim().parse::<u64>() { Ok(v) => v, Err(_) => 1 }) * 1024 * 1024
    } else if let Some(n) = s.strip_suffix("kb") {
        (match n.trim().parse::<u64>() { Ok(v) => v, Err(_) => 1 }) * 1024
    } else {
        match s.parse::<u64>() { Ok(v) => v, Err(_) => 100 * 1024 * 1024 }
    }
}
