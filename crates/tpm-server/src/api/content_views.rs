use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use sea_orm::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::search::{FilterOp, SearchFilter};
use crate::api::Paginated;
use crate::entities::{content_view, content_view_packages, package};
use crate::error::AppError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateContentView {
    pub name: String,
    pub description: Option<String>,
    pub filter_rules: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateContentView {
    pub name: Option<String>,
    pub description: Option<Option<String>>,
    pub filter_rules: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct ContentViewResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
    pub filter_rules: serde_json::Value,
    pub published_at: Option<String>,
    pub version: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl From<content_view::Model> for ContentViewResponse {
    fn from(m: content_view::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            description: m.description,
            status: m.status,
            filter_rules: m.filter_rules,
            published_at: m.published_at.map(|t| t.to_rfc3339()),
            version: m.version,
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
) -> Result<Json<Paginated<ContentViewResponse>>, AppError> {
    let page = match params.page { Some(v) => v, None => 1 }.max(1);
    let per_page = match params.per_page { Some(v) => v, None => 50 }.min(200);
    let offset = (page - 1) * per_page;

    let mut select = content_view::Entity::find();

    if let Some(ref search) = params.search {
        let filter = SearchFilter::parse(search);
        let mut condition = sea_orm::Condition::all();

        if let Some(op) = filter.find("name") {
            condition = condition.add(match op {
                FilterOp::Eq(_, v) => content_view::Column::Name.eq(v.clone()),
                FilterOp::Like(_, v) => content_view::Column::Name.like(format!("%{}%", v)),
                FilterOp::Ne(_, v) => content_view::Column::Name.ne(v.clone()),
            });
        }
        if let Some(op) = filter.find("status") {
            condition = condition.add(match op {
                FilterOp::Eq(_, v) => content_view::Column::Status.eq(v.clone()),
                FilterOp::Like(_, v) => content_view::Column::Status.like(format!("%{}%", v)),
                FilterOp::Ne(_, v) => content_view::Column::Status.ne(v.clone()),
            });
        }

        if !condition.is_empty() {
            select = select.filter(condition);
        }
    }

    let total_count = select.clone().count(&state.db).await?;
    let items = select
        .order_by_desc(content_view::Column::CreatedAt)
        .offset(offset)
        .limit(per_page)
        .all(&state.db)
        .await?
        .into_iter()
        .map(ContentViewResponse::from)
        .collect();

    Ok(Json(Paginated { items, total_count, page, per_page }))
}

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ContentViewResponse>, AppError> {
    let cv = content_view::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(ContentViewResponse::from(cv)))
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateContentView>,
) -> Result<(StatusCode, Json<ContentViewResponse>), AppError> {
    let now = chrono::Utc::now();
    let filter_rules = match input.filter_rules {
        Some(v) => v,
        None => serde_json::json!([]),
    };
    let model = content_view::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(input.name),
        description: Set(input.description),
        status: Set("draft".to_string()),
        filter_rules: Set(filter_rules),
        published_at: Set(None),
        version: Set(1),
        created_at: Set(now.into()),
        updated_at: Set(now.into()),
    };
    let result = model.insert(&state.db).await?;
    Ok((StatusCode::CREATED, Json(ContentViewResponse::from(result))))
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateContentView>,
) -> Result<Json<ContentViewResponse>, AppError> {
    let cv = content_view::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    if cv.status == "published" {
        return Err(AppError::BadRequest(
            "cannot modify a published content view; create a new version instead".to_string(),
        ));
    }

    let mut active: content_view::ActiveModel = cv.into();

    if let Some(v) = input.name {
        active.name = Set(v);
    }
    if let Some(v) = input.description {
        active.description = Set(v);
    }
    if let Some(v) = input.filter_rules {
        active.filter_rules = Set(v);
    }
    active.updated_at = Set(chrono::Utc::now().into());

    let result = active.update(&state.db).await?;
    Ok(Json(ContentViewResponse::from(result)))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let _cv = content_view::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    let env_count = crate::entities::environment::Entity::find()
        .filter(crate::entities::environment::Column::ContentViewId.eq(id))
        .count(&state.db)
        .await?;
    if env_count > 0 {
        return Err(AppError::BadRequest(
            "content view is promoted to an environment; demote first".to_string(),
        ));
    }

    content_view::Entity::delete_by_id(id).exec(&state.db).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Serialize)]
pub struct PublishResponse {
    pub id: Uuid,
    pub version: i32,
    pub published_at: String,
    pub packages_included: u64,
}

pub async fn publish(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<PublishResponse>, AppError> {
    let cv = content_view::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    if cv.status == "published" {
        return Err(AppError::BadRequest(
            "content view is already published".to_string(),
        ));
    }

    let rules: Vec<FilterRule> = serde_json::from_value(cv.filter_rules.clone())
        .map_err(|e| AppError::BadRequest(format!("invalid filter_rules: {}", e)))?;

    let now = chrono::Utc::now();

    content_view_packages::Entity::delete_many()
        .filter(content_view_packages::Column::ContentViewId.eq(id))
        .exec(&state.db)
        .await?;

    let mut select = package::Entity::find();

    let mut include_parts: Vec<sea_orm::sea_query::SimpleExpr> = Vec::new();
    let mut has_includes = false;

    for rule in &rules {
        match rule.op.as_str() {
            "include" => {
                has_includes = true;
                for (key, value) in &rule.criteria {
                    match key.as_str() {
                        "name" => {
                            include_parts
                                .push(package::Column::Name.like(format!("%{}%", value)));
                        }
                        "arch" => {
                            include_parts.push(package::Column::Arch.eq(value.clone()));
                        }
                        _ => {}
                    }
                }
            }
            "exclude" => {
                for (key, value) in &rule.criteria {
                    match key.as_str() {
                        "name" => {
                            select = select
                                .filter(package::Column::Name.not_like(format!("%{}%", value)));
                        }
                        "arch" => {
                            select = select.filter(package::Column::Arch.ne(value.clone()));
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    if has_includes && !include_parts.is_empty() {
        let mut include_condition = sea_orm::Condition::any();
        for part in include_parts {
            include_condition = include_condition.add(part);
        }
        select = select.filter(include_condition);
    }

    let matching_packages = select.all(&state.db).await?;
    let count = matching_packages.len() as u64;

    for pkg in &matching_packages {
        let join = content_view_packages::ActiveModel {
            id: Set(Uuid::new_v4()),
            content_view_id: Set(id),
            package_id: Set(pkg.id),
        };
        join.insert(&state.db).await?;
    }

    let version = cv.version;
    let mut active: content_view::ActiveModel = cv.into();
    active.status = Set("published".to_string());
    active.published_at = Set(Some(now.into()));
    active.updated_at = Set(now.into());
    active.update(&state.db).await?;

    Ok(Json(PublishResponse {
        id,
        version,
        published_at: now.to_rfc3339(),
        packages_included: count,
    }))
}

#[derive(Debug, Deserialize)]
struct FilterRule {
    op: String,
    criteria: serde_json::Map<String, serde_json::Value>,
}
