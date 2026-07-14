use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "composite_content_view_members")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub composite_id: Uuid,
    pub content_view_id: Uuid,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::composite_content_views::Entity",
        from = "Column::CompositeId",
        to = "super::composite_content_views::Column::Id"
    )]
    CompositeContentView,
    #[sea_orm(
        belongs_to = "super::content_view::Entity",
        from = "Column::ContentViewId",
        to = "super::content_view::Column::Id"
    )]
    ContentView,
}

impl Related<super::composite_content_views::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::CompositeContentView.def()
    }
}

impl Related<super::content_view::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ContentView.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
