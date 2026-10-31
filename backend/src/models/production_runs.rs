use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "production_runs")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i32,
    pub manufacturing_order_id: Option<i32>,
    pub work_center_id: Option<i32>,
    pub operator_id: Option<i32>,
    pub start_time: Option<NaiveDateTime>,
    pub end_time: Option<NaiveDateTime>,
    pub actual_quantity: Option<f64>,
    pub status: String, // 'planned', 'in_progress', 'completed', 'cancelled'
    pub notes: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_one = "super::manufacturing_orders::Entity")]
    ManufacturingOrder,
    #[sea_orm(has_one = "super::work_centers::Entity")]
    WorkCenter,
    #[sea_orm(has_one = "super::users::Entity")]
    Operator,
}

impl Related<super::manufacturing_orders::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ManufacturingOrder.def()
    }
}

impl Related<super::work_centers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkCenter.def()
    }
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Operator.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateProductionRun {
    pub manufacturing_order_id: Option<i32>,
    pub work_center_id: Option<i32>,
    pub operator_id: Option<i32>,
    pub start_time: Option<NaiveDateTime>,
    pub end_time: Option<NaiveDateTime>,
    pub actual_quantity: Option<f64>,
    pub status: String,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateProductionRun {
    pub manufacturing_order_id: Option<i32>,
    pub work_center_id: Option<i32>,
    pub operator_id: Option<i32>,
    pub start_time: Option<NaiveDateTime>,
    pub end_time: Option<NaiveDateTime>,
    pub actual_quantity: Option<f64>,
    pub status: Option<String>,
    pub notes: Option<String>,
}