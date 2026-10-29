use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sqlx::FromRow;

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct WorkOrder {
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