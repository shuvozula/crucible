use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sqlx::FromRow;

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct WorkInstruction {
    pub id: i32,
    pub asset_id: Option<i32>,
    pub version: String,
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub status: String, // 'draft', 'approved', 'active', 'obsolete'
    pub created_by: Option<i32>,
    pub approved_by: Option<i32>,
    pub approved_at: Option<NaiveDateTime>,
    pub effective_date: Option<chrono::NaiveDate>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateWorkInstruction {
    pub asset_id: Option<i32>,
    pub version: String,
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub status: String,
    pub created_by: Option<i32>,
    pub approved_by: Option<i32>,
    pub effective_date: Option<chrono::NaiveDate>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateWorkInstruction {
    pub asset_id: Option<i32>,
    pub version: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub content: Option<String>,
    pub status: Option<String>,
    pub created_by: Option<i32>,
    pub approved_by: Option<i32>,
    pub approved_at: Option<NaiveDateTime>,
    pub effective_date: Option<chrono::NaiveDate>,
}