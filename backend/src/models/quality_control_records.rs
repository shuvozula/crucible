use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sqlx::FromRow;

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct QualityControlRecord {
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