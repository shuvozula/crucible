use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "manufacturing_orders")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i32,
    pub mo_number: String,
    pub work_order_id: Option<i32>,
    pub asset_id: Option<i32>,
    pub quantity: f64,
    pub status: String, // 'draft', 'approved', 'in_progress', 'completed', 'cancelled'
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub actual_start_date: Option<NaiveDateTime>,
    pub actual_end_date: Option<NaiveDateTime>,
    pub work_center_id: Option<i32>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_one = "super::work_orders::Entity")]
    WorkOrder,
    #[sea_orm(has_one = "super::assets::Entity")]
    Asset,
    #[sea_orm(has_one = "super::work_centers::Entity")]
    WorkCenter,
    #[sea_orm(has_one = "super::users::Entity")]
    AssignedUser,
    #[sea_orm(has_many = "super::production_runs::Entity")]
    ProductionRuns,
}

impl Related<super::work_orders::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkOrder.def()
    }
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Asset.def()
    }
}

impl Related<super::work_centers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkCenter.def()
    }
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::AssignedUser.def()
    }
}

impl Related<super::production_runs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ProductionRuns.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateManufacturingOrder {
    pub mo_number: String,
    pub work_order_id: Option<i32>,
    pub asset_id: Option<i32>,
    pub quantity: f64,
    pub status: String,
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub work_center_id: Option<i32>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateManufacturingOrder {
    pub mo_number: Option<String>,
    pub work_order_id: Option<i32>,
    pub asset_id: Option<i32>,
    pub quantity: Option<f64>,
    pub status: Option<String>,
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub actual_start_date: Option<NaiveDateTime>,
    pub actual_end_date: Option<NaiveDateTime>,
    pub work_center_id: Option<i32>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
}