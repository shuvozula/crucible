use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "work_orders")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i32,
    pub work_order_number: String,
    pub asset_id: Option<i32>,
    pub quantity: f64,
    pub priority: String, // 'low', 'medium', 'high', 'urgent'
    pub status: String, // 'pending', 'approved', 'in_progress', 'completed', 'cancelled'
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub actual_start_date: Option<NaiveDateTime>,
    pub actual_end_date: Option<NaiveDateTime>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_one = "super::assets::Entity")]
    Asset,
    #[sea_orm(has_one = "super::users::Entity")]
    AssignedUser,
    #[sea_orm(has_many = "super::work_instruction_steps::Entity")]
    WorkInstructionSteps,
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Asset.def()
    }
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::AssignedUser.def()
    }
}

impl Related<super::work_instruction_steps::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkInstructionSteps.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateWorkOrder {
    pub work_order_number: String,
    pub asset_id: Option<i32>,
    pub quantity: f64,
    pub priority: String,
    pub status: String,
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateWorkOrder {
    pub work_order_number: Option<String>,
    pub asset_id: Option<i32>,
    pub quantity: Option<f64>,
    pub priority: Option<String>,
    pub status: Option<String>,
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub actual_start_date: Option<NaiveDateTime>,
    pub actual_end_date: Option<NaiveDateTime>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
}