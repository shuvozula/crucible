use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "quality_control_records")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i32,
    pub production_run_id: Option<i32>,
    pub asset_id: Option<i32>,
    pub inspection_date: chrono::NaiveDate,
    pub inspector_id: Option<i32>,
    pub status: String, // 'pending', 'passed', 'failed'
    pub findings: Option<String>,
    pub corrective_actions: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_one = "super::production_runs::Entity")]
    ProductionRun,
    #[sea_orm(has_one = "super::assets::Entity")]
    Asset,
    #[sea_orm(has_one = "super::users::Entity")]
    Inspector,
}

impl Related<super::production_runs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ProductionRun.def()
    }
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Asset.def()
    }
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Inspector.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateQualityControlRecord {
    pub production_run_id: Option<i32>,
    pub asset_id: Option<i32>,
    pub inspection_date: chrono::NaiveDate,
    pub inspector_id: Option<i32>,
    pub status: String,
    pub findings: Option<String>,
    pub corrective_actions: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateQualityControlRecord {
    pub production_run_id: Option<i32>,
    pub asset_id: Option<i32>,
    pub inspection_date: Option<chrono::NaiveDate>,
    pub inspector_id: Option<i32>,
    pub status: Option<String>,
    pub findings: Option<String>,
    pub corrective_actions: Option<String>,
}