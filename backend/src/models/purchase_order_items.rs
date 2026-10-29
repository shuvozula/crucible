use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sqlx::FromRow;

#[derive(FromRow, Serialize, Deserialize, Debug, Clone)]
pub struct PurchaseOrderItem {
    pub id: i32,
    pub purchase_order_id: i32,
    pub asset_id: Option<i32>,
    pub quantity: f64,
    pub unit_price: f64,
    pub total_price: f64,
    pub delivery_date: Option<chrono::NaiveDate>,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreatePurchaseOrderItem {
    pub purchase_order_id: i32,
    pub asset_id: Option<i32>,
    pub quantity: f64,
    pub unit_price: f64,
    pub total_price: f64,
    pub delivery_date: Option<chrono::NaiveDate>,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdatePurchaseOrderItem {
    pub purchase_order_id: Option<i32>,
    pub asset_id: Option<i32>,
    pub quantity: Option<f64>,
    pub unit_price: Option<f64>,
    pub total_price: Option<f64>,
    pub delivery_date: Option<chrono::NaiveDate>,
    pub notes: Option<String>,
}