use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sqlx::FromRow;

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct Mbom {
    pub id: i32,
    pub asset_id: Option<i32>,
    pub version: String,
    pub description: Option<String>,
    pub effective_date: Option<chrono::NaiveDate>,
    pub status: String, // 'active', 'inactive', 'draft'
    pub created_by: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateMbom {
    pub asset_id: Option<i32>,
    pub version: String,
    pub description: Option<String>,
    pub effective_date: Option<chrono::NaiveDate>,
    pub status: String,
    pub created_by: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateMbom {
    pub asset_id: Option<i32>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub effective_date: Option<chrono::NaiveDate>,
    pub status: Option<String>,
    pub created_by: Option<i32>,
}