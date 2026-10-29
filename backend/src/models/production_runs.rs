use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sqlx::FromRow;

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct ProductionRun {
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