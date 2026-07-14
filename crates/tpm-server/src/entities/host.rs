use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "hosts")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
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
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::location::Entity",
        from = "Column::LocationId",
        to = "super::location::Column::Id"
    )]
    Location,
    #[sea_orm(has_many = "super::host_facts::Entity")]
    HostFacts,
    #[sea_orm(has_many = "super::host_installed_packages::Entity")]
    HostInstalledPackages,
    #[sea_orm(has_many = "super::group_members::Entity")]
    GroupMembers,
    #[sea_orm(has_many = "super::activation_key_usage::Entity")]
    ActivationKeyUsage,
}

impl Related<super::location::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Location.def()
    }
}

impl Related<super::host_facts::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::HostFacts.def()
    }
}

impl Related<super::host_installed_packages::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::HostInstalledPackages.def()
    }
}

impl Related<super::group_members::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::GroupMembers.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
