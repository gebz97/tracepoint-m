use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "environments")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub priority: i32,
    pub content_view_id: Option<Uuid>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::content_view::Entity",
        from = "Column::ContentViewId",
        to = "super::content_view::Column::Id"
    )]
    ContentView,
    #[sea_orm(has_many = "super::environment_content_views::Entity")]
    EnvironmentContentViews,
}

impl Related<super::content_view::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ContentView.def()
    }
}

impl Related<super::environment_content_views::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::EnvironmentContentViews.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
