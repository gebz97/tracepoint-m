use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use sea_orm::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::search::{FilterOp, SearchFilter};
use crate::api::Paginated;
use crate::entities::host;
use crate::error::AppError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateHost {
    pub name: String,
    pub ip_address: Option<String>,
    pub os_family: String,
    pub os_version: Option<String>,
    pub architecture: Option<String>,
    pub kernel_version: Option<String>,
    pub location_id: Option<Uuid>,
    pub ssh_user: Option<String>,
    pub ssh_port: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateHost {
    pub name: Option<String>,
    pub ip_address: Option<Option<String>>,
    pub os_family: Option<String>,
    pub os_version: Option<Option<String>>,
    pub architecture: Option<Option<String>>,
    pub kernel_version: Option<Option<String>>,
    pub status: Option<String>,
    pub location_id: Option<Option<Uuid>>,
    pub ssh_user: Option<Option<String>>,
    pub ssh_port: Option<Option<i32>>,
}

#[derive(Debug, Serialize)]
pub struct HostResponse {
    pub id: Uuid,
    pub name: String,
    pub ip_address: Option<String>,
    pub os_family: String,
    pub os_version: Option<String>,
    pub architecture: Option<String>,
    pub kernel_version: Option<String>,
    pub status: String,
    pub location_id: Option<Uuid>,
    pub ssh_user: Option<String>,
    pub ssh_port: Option<i32>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<host::Model> for HostResponse {
    fn from(m: host::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            ip_address: m.ip_address,
            os_family: m.os_family,
            os_version: m.os_version,
            architecture: m.architecture,
            kernel_version: m.kernel_version,
            status: m.status,
            location_id: m.location_id,
            ssh_user: m.ssh_user,
            ssh_port: m.ssh_port,
            created_at: m.created_at.to_rfc3339(),
            updated_at: m.updated_at.to_rfc3339(),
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
) -> Result<Json<Paginated<HostResponse>>, AppError> {
    let page = match params.page { Some(v) => v, None => 1 }.max(1);
    let per_page = match params.per_page { Some(v) => v, None => 50 }.min(200);
    let offset = (page - 1) * per_page;

    let mut select = host::Entity::find();

    if let Some(ref search) = params.search {
        let filter = SearchFilter::parse(search);
        let mut condition = sea_orm::Condition::all();

        if let Some(op) = filter.find("name") {
            condition = condition.add(match op {
                FilterOp::Eq(_, v) => host::Column::Name.eq(v.clone()),
                FilterOp::Like(_, v) => host::Column::Name.like(format!("%{}%", v)),
                FilterOp::Ne(_, v) => host::Column::Name.ne(v.clone()),
            });
        }
        if let Some(op) = filter.find("os") {
            condition = condition.add(match op {
                FilterOp::Eq(_, v) => host::Column::OsFamily.eq(v.clone()),
                FilterOp::Like(_, v) => host::Column::OsFamily.like(format!("%{}%", v)),
                FilterOp::Ne(_, v) => host::Column::OsFamily.ne(v.clone()),
            });
        }
        if let Some(op) = filter.find("status") {
            condition = condition.add(match op {
                FilterOp::Eq(_, v) => host::Column::Status.eq(v.clone()),
                FilterOp::Like(_, v) => host::Column::Status.like(format!("%{}%", v)),
                FilterOp::Ne(_, v) => host::Column::Status.ne(v.clone()),
            });
        }
        if let Some(op) = filter.find("location") {
            match op {
                FilterOp::Eq(_, v) => {
                    let uuid = uuid::Uuid::parse_str(v)
                        .map_err(|_| AppError::Internal("invalid location UUID".to_string()))?;
                    condition = condition.add(host::Column::LocationId.eq(uuid));
                }
                FilterOp::Ne(_, v) => {
                    let uuid = uuid::Uuid::parse_str(v)
                        .map_err(|_| AppError::Internal("invalid location UUID".to_string()))?;
                    condition = condition.add(host::Column::LocationId.ne(uuid));
                }
                FilterOp::Like(_, _) => {} // location UUID doesn't support LIKE
            }
        }

        if !condition.is_empty() {
            select = select.filter(condition);
        }
    }

    let total_count = select.clone().count(&state.db).await?;
    let items = select
        .order_by_desc(host::Column::CreatedAt)
        .offset(offset)
        .limit(per_page)
        .all(&state.db)
        .await?
        .into_iter()
        .map(HostResponse::from)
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
) -> Result<Json<HostResponse>, AppError> {
    let host = host::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(HostResponse::from(host)))
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateHost>,
) -> Result<(StatusCode, Json<HostResponse>), AppError> {
    let now = chrono::Utc::now();
    let ssh_user = match input.ssh_user {
        Some(v) => v,
        None => "root".to_string(),
    };
    let ssh_port = match input.ssh_port {
        Some(v) => v,
        None => 22,
    };
    let model = host::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(input.name),
        ip_address: Set(input.ip_address),
        os_family: Set(input.os_family),
        os_version: Set(input.os_version),
        architecture: Set(input.architecture),
        kernel_version: Set(input.kernel_version),
        status: Set("active".to_string()),
        location_id: Set(input.location_id),
        ssh_user: Set(Some(ssh_user)),
        ssh_port: Set(Some(ssh_port)),
        created_at: Set(now.into()),
        updated_at: Set(now.into()),
    };

    let result = model.insert(&state.db).await?;
    Ok((StatusCode::CREATED, Json(HostResponse::from(result))))
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateHost>,
) -> Result<Json<HostResponse>, AppError> {
    let mut active: host::ActiveModel = host::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?
        .into();

    if let Some(v) = input.name {
        active.name = Set(v);
    }
    if let Some(v) = input.ip_address {
        active.ip_address = Set(v);
    }
    if let Some(v) = input.os_family {
        active.os_family = Set(v);
    }
    if let Some(v) = input.os_version {
        active.os_version = Set(v);
    }
    if let Some(v) = input.architecture {
        active.architecture = Set(v);
    }
    if let Some(v) = input.kernel_version {
        active.kernel_version = Set(v);
    }
    if let Some(v) = input.status {
        active.status = Set(v);
    }
    if let Some(v) = input.location_id {
        active.location_id = Set(v);
    }
    if let Some(v) = input.ssh_user {
        active.ssh_user = Set(v);
    }
    if let Some(v) = input.ssh_port {
        active.ssh_port = Set(v);
    }

    active.updated_at = Set(chrono::Utc::now().into());

    let result = active.update(&state.db).await?;
    Ok(Json(HostResponse::from(result)))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = host::Entity::delete_by_id(id).exec(&state.db).await?;

    if result.rows_affected == 0 {
        return Err(AppError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct RegisterHost {
    pub name: String,
    pub ip_address: Option<String>,
    pub os_family: Option<String>,
    pub os_version: Option<String>,
    pub architecture: Option<String>,
    pub kernel_version: Option<String>,
    pub ssh_user: Option<String>,
    pub ssh_port: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct RegisterHostResponse {
    pub id: Uuid,
    pub name: String,
    pub registered: bool,
}

pub async fn register(
    State(state): State<AppState>,
    Json(input): Json<RegisterHost>,
) -> Result<(StatusCode, Json<RegisterHostResponse>), AppError> {
    let now = chrono::Utc::now();

    let existing = host::Entity::find()
        .filter(host::Column::Name.eq(&input.name))
        .one(&state.db)
        .await?;

    if let Some(m) = existing {
        return Ok((
            StatusCode::OK,
            Json(RegisterHostResponse {
                id: m.id,
                name: m.name,
                registered: false,
            }),
        ));
    }

    let os_family = match input.os_family {
        Some(v) => v,
        None => "unknown".to_string(),
    };
    let ssh_user = match input.ssh_user {
        Some(v) => v,
        None => "root".to_string(),
    };
    let ssh_port = match input.ssh_port {
        Some(v) => v,
        None => 22,
    };

    let model = host::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(input.name),
        ip_address: Set(input.ip_address),
        os_family: Set(os_family),
        os_version: Set(input.os_version),
        architecture: Set(input.architecture),
        kernel_version: Set(input.kernel_version),
        status: Set("active".to_string()),
        location_id: Set(None),
        ssh_user: Set(Some(ssh_user)),
        ssh_port: Set(Some(ssh_port)),
        created_at: Set(now.into()),
        updated_at: Set(now.into()),
    };

    let result = model.insert(&state.db).await?;
    Ok((
        StatusCode::CREATED,
        Json(RegisterHostResponse {
            id: result.id,
            name: result.name,
            registered: true,
        }),
    ))
}

#[derive(Debug, Serialize)]
pub struct CollectFactsResponse {
    pub host_id: Uuid,
    pub facts_collected: bool,
}

pub async fn collect_facts(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<CollectFactsResponse>, AppError> {
    let h = host::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    let key_path = state.config.ssh_key_path();
    let facts = crate::ssh::facts::collect_facts(&h, &key_path)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    crate::ssh::facts::store_facts(&state.db, id, &facts).await?;

    Ok(Json(CollectFactsResponse {
        host_id: id,
        facts_collected: true,
    }))
}

#[derive(Debug, Serialize)]
pub struct HostFactsResponse {
    pub host_id: Uuid,
    pub facts: std::collections::HashMap<String, String>,
    pub installed_packages_count: u64,
}

pub async fn get_facts(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<HostFactsResponse>, AppError> {
    let _ = host::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    let facts_models = crate::entities::host_facts::Entity::find()
        .filter(crate::entities::host_facts::Column::HostId.eq(id))
        .all(&state.db)
        .await?;

    let mut facts = std::collections::HashMap::new();
    for f in facts_models {
        facts.insert(f.fact_key, f.fact_value);
    }

    let packages_count = crate::entities::host_installed_packages::Entity::find()
        .filter(crate::entities::host_installed_packages::Column::HostId.eq(id))
        .count(&state.db)
        .await?;

    Ok(Json(HostFactsResponse {
        host_id: id,
        facts,
        installed_packages_count: packages_count,
    }))
}

#[derive(Debug, Deserialize)]
pub struct DeployReposRequest {
    pub repo_ids: Vec<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct DeployReposResponse {
    pub host_id: Uuid,
    pub results: Vec<String>,
}

pub async fn deploy_repos(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<DeployReposRequest>,
) -> Result<Json<DeployReposResponse>, AppError> {
    let h = host::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    let mut repos = Vec::new();
    for repo_id in &input.repo_ids {
        let r = crate::entities::repo::Entity::find_by_id(*repo_id)
            .one(&state.db)
            .await?
            .ok_or(AppError::NotFound)?;
        repos.push(r);
    }

    let deployments = crate::ssh::repo_deploy::generate_repo_config(&h.os_family, &repos);
    let key_path = state.config.ssh_key_path();
    let results = crate::ssh::repo_deploy::deploy_to_host(&h, &key_path, &deployments)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(DeployReposResponse {
        host_id: id,
        results,
    }))
}
