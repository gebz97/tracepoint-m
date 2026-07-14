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
