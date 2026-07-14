use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "errata")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub errata_id: String,
    pub severity: String,
    pub title: String,
    pub description: Option<String>,
    pub issue_date: Option<DateTimeWithTimeZone>,
    pub source: String,
    pub cve_ids: Vec<String>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::errata_packages::Entity")]
    ErrataPackages,
}

impl Related<super::errata_packages::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ErrataPackages.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
