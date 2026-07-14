use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use sea_orm::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::search::{FilterOp, SearchFilter};
use crate::api::Paginated;
use crate::entities::{environment, environment_content_views};
use crate::error::AppError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateEnvironment {
    pub name: String,
    pub description: Option<String>,
    pub priority: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateEnvironment {
    pub name: Option<String>,
    pub description: Option<Option<String>>,
    pub priority: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct EnvironmentResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub priority: i32,
    pub content_view_id: Option<Uuid>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<environment::Model> for EnvironmentResponse {
    fn from(m: environment::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            description: m.description,
            priority: m.priority,
            content_view_id: m.content_view_id,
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
) -> Result<Json<Paginated<EnvironmentResponse>>, AppError> {
    let page = match params.page { Some(v) => v, None => 1 }.max(1);
    let per_page = match params.per_page { Some(v) => v, None => 50 }.min(200);
    let offset = (page - 1) * per_page;

    let mut select = environment::Entity::find();

    if let Some(ref search) = params.search {
        let filter = SearchFilter::parse(search);
        let mut condition = sea_orm::Condition::all();

        if let Some(op) = filter.find("name") {
            condition = condition.add(match op {
                FilterOp::Eq(_, v) => environment::Column::Name.eq(v.clone()),
                FilterOp::Like(_, v) => environment::Column::Name.like(format!("%{}%", v)),
                FilterOp::Ne(_, v) => environment::Column::Name.ne(v.clone()),
            });
        }
        if let Some(op) = filter.find("priority") {
            if let Ok(val) = op.value().parse::<i32>() {
                condition = condition.add(match op {
                    FilterOp::Eq(_, _) => environment::Column::Priority.eq(val),
                    FilterOp::Ne(_, _) => environment::Column::Priority.ne(val),
                    FilterOp::Like(_, _) => environment::Column::Priority.eq(val),
                });
            }
        }

        if !condition.is_empty() {
            select = select.filter(condition);
        }
    }

    let total_count = select.clone().count(&state.db).await?;
    let items = select
        .order_by_asc(environment::Column::Priority)
        .offset(offset)
        .limit(per_page)
        .all(&state.db)
        .await?
        .into_iter()
        .map(EnvironmentResponse::from)
        .collect();

    Ok(Json(Paginated { items, total_count, page, per_page }))
}

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<EnvironmentResponse>, AppError> {
    let env = environment::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(EnvironmentResponse::from(env)))
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateEnvironment>,
) -> Result<(StatusCode, Json<EnvironmentResponse>), AppError> {
    let now = chrono::Utc::now();
    let priority = match input.priority {
        Some(v) => v,
        None => 0,
    };
    let model = environment::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(input.name),
        description: Set(input.description),
        priority: Set(priority),
        content_view_id: Set(None),
        created_at: Set(now.into()),
        updated_at: Set(now.into()),
    };
    let result = model.insert(&state.db).await?;
    Ok((StatusCode::CREATED, Json(EnvironmentResponse::from(result))))
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateEnvironment>,
) -> Result<Json<EnvironmentResponse>, AppError> {
    let mut active: environment::ActiveModel = environment::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?
        .into();

    if let Some(v) = input.name {
        active.name = Set(v);
    }
    if let Some(v) = input.description {
        active.description = Set(v);
    }
    if let Some(v) = input.priority {
        active.priority = Set(v);
    }
    active.updated_at = Set(chrono::Utc::now().into());

    let result = active.update(&state.db).await?;
    Ok(Json(EnvironmentResponse::from(result)))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = environment::Entity::delete_by_id(id).exec(&state.db).await?;
    if result.rows_affected == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct PromoteRequest {
    pub content_view_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct PromoteResponse {
    pub environment_id: Uuid,
    pub content_view_id: Uuid,
    pub promoted_at: String,
}

pub async fn promote(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<PromoteRequest>,
) -> Result<Json<PromoteResponse>, AppError> {
    let env = environment::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    let cv = crate::entities::content_view::Entity::find_by_id(input.content_view_id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    if cv.status != "published" {
        return Err(AppError::BadRequest(
            "content view must be published before promotion".to_string(),
        ));
    }

    let now = chrono::Utc::now();

    environment_content_views::Entity::delete_many()
        .filter(environment_content_views::Column::EnvironmentId.eq(id))
        .exec(&state.db)
        .await?;

    let binding = environment_content_views::ActiveModel {
        id: Set(Uuid::new_v4()),
        environment_id: Set(id),
        content_view_id: Set(input.content_view_id),
        promoted_at: Set(now.into()),
    };
    binding.insert(&state.db).await?;

    let mut env_active: environment::ActiveModel = env.into();
    env_active.content_view_id = Set(Some(input.content_view_id));
    env_active.updated_at = Set(now.into());
    env_active.update(&state.db).await?;

    Ok(Json(PromoteResponse {
        environment_id: id,
        content_view_id: input.content_view_id,
        promoted_at: now.to_rfc3339(),
    }))
}
