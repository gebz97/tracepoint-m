use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "tasks")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub priority: i32,
    pub parent_task_id: Option<Uuid>,
    pub depends_on: Vec<Uuid>,
    pub payload: Json,
    pub result: Option<Json>,
    pub timeout_ms: Option<i64>,
    pub max_retries: i32,
    pub retry_count: i32,
    pub created_at: DateTimeWithTimeZone,
    pub started_at: Option<DateTimeWithTimeZone>,
    pub completed_at: Option<DateTimeWithTimeZone>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::task_spans::Entity")]
    TaskSpans,
}

impl Related<super::task_spans::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::TaskSpans.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
