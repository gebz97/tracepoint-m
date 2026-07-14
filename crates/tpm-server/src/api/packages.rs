use axum::extract::{Path, State};
use axum::Json;
use sea_orm::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::search::{FilterOp, SearchFilter};
use crate::api::Paginated;
use crate::entities::package;
use crate::error::AppError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct ListParams {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
    pub search: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PackageResponse {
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
    pub description: Option<String>,
    pub created_at: String,
}

impl From<package::Model> for PackageResponse {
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
            description: m.description,
            created_at: m.created_at.to_rfc3339(),
        }
    }
}

pub async fn list(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<ListParams>,
) -> Result<Json<Paginated<PackageResponse>>, AppError> {
    let page = match params.page { Some(v) => v, None => 1 }.max(1);
    let per_page = match params.per_page { Some(v) => v, None => 50 }.min(200);
    let offset = (page - 1) * per_page;

    let mut select = package::Entity::find();

    if let Some(ref search) = params.search {
        let filter = SearchFilter::parse(search);
        let mut condition = sea_orm::Condition::all();

        if let Some(op) = filter.find("name") {
            condition = condition.add(match op {
                FilterOp::Eq(_, v) => package::Column::Name.eq(v.clone()),
                FilterOp::Like(_, v) => package::Column::Name.like(format!("%{}%", v)),
                FilterOp::Ne(_, v) => package::Column::Name.ne(v.clone()),
            });
        }
        if let Some(op) = filter.find("version") {
            condition = condition.add(match op {
                FilterOp::Eq(_, v) => package::Column::Version.eq(v.clone()),
                FilterOp::Like(_, v) => package::Column::Version.like(format!("%{}%", v)),
                FilterOp::Ne(_, v) => package::Column::Version.ne(v.clone()),
            });
        }
        if let Some(op) = filter.find("arch") {
            condition = condition.add(match op {
                FilterOp::Eq(_, v) => package::Column::Arch.eq(v.clone()),
                FilterOp::Like(_, v) => package::Column::Arch.like(format!("%{}%", v)),
                FilterOp::Ne(_, v) => package::Column::Arch.ne(v.clone()),
            });
        }
        if let Some(op) = filter.find("pkg_type") {
            condition = condition.add(match op {
                FilterOp::Eq(_, v) => package::Column::PkgType.eq(v.clone()),
                FilterOp::Like(_, v) => package::Column::PkgType.like(format!("%{}%", v)),
                FilterOp::Ne(_, v) => package::Column::PkgType.ne(v.clone()),
            });
        }

        if !condition.is_empty() {
            select = select.filter(condition);
        }
    }

    let total_count = select.clone().count(&state.db).await?;
    let items = select
        .order_by_desc(package::Column::CreatedAt)
        .offset(offset)
        .limit(per_page)
        .all(&state.db)
        .await?
        .into_iter()
        .map(PackageResponse::from)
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
) -> Result<Json<PackageResponse>, AppError> {
    let pkg = package::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(PackageResponse::from(pkg)))
}
