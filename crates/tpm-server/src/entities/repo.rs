use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "repos")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub name: String,
    pub url: String,
    pub repo_type: String,
    pub sync_status: String,
    pub last_synced_at: Option<DateTimeWithTimeZone>,
    pub package_count: i32,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::repo_packages::Entity")]
    RepoPackages,
}

impl Related<super::repo_packages::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::RepoPackages.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
