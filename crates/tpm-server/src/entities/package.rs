use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "packages")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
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
    pub created_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::repo_packages::Entity")]
    RepoPackages,
    #[sea_orm(has_many = "super::content_view_packages::Entity")]
    ContentViewPackages,
    #[sea_orm(has_many = "super::errata_packages::Entity")]
    ErrataPackages,
}

impl Related<super::repo_packages::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::RepoPackages.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
