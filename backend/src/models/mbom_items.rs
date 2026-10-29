use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sqlx::FromRow;

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct MbomItem {
    pub id: i32,
    pub mbom_id: i32,
    pub component_asset_id: Option<i32>,
    pub quantity: f64,
    pub unit_of_measure: Option<String>,
    pub bom_level: i32,
    pub sequence_number: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateMbomItem {
    pub mbom_id: i32,
    pub component_asset_id: Option<i32>,
    pub quantity: f64,
    pub unit_of_measure: Option<String>,
    pub bom_level: i32,
    pub sequence_number: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateMbomItem {
    pub mbom_id: Option<i32>,
    pub component_asset_id: Option<i32>,
    pub quantity: Option<f64>,
    pub unit_of_measure: Option<String>,
    pub bom_level: Option<i32>,
    pub sequence_number: Option<i32>,
    pub notes: Option<String>,
}