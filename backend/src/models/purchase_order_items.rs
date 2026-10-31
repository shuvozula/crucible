use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "purchase_order_items")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i32,
    pub purchase_order_id: i32,
    pub asset_id: Option<i32>,
    pub quantity: f64,
    pub unit_price: f64,
    pub total_price: f64,
    pub delivery_date: Option<chrono::NaiveDate>,
    pub notes: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_one = "super::purchase_orders::Entity")]
    PurchaseOrder,
    #[sea_orm(has_one = "super::assets::Entity")]
    Asset,
}

impl Related<super::purchase_orders::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PurchaseOrder.def()
    }
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Asset.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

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