use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "content_views")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
    pub filter_rules: Json,
    pub published_at: Option<DateTimeWithTimeZone>,
    pub version: i32,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::content_view_packages::Entity")]
    ContentViewPackages,
    #[sea_orm(has_many = "super::environment::Entity")]
    Environments,
    #[sea_orm(has_many = "super::environment_content_views::Entity")]
    EnvironmentContentViews,
}

impl Related<super::content_view_packages::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ContentViewPackages.def()
    }
}

impl Related<super::environment::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Environments.def()
    }
}

impl Related<super::environment_content_views::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::EnvironmentContentViews.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
