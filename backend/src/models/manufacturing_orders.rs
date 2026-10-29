use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sqlx::FromRow;

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct ManufacturingOrder {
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