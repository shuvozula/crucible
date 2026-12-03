use serde::{Deserialize, Serialize};
use chrono::NaiveDate;
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "purchase_orders")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub po_number: String,
    pub supplier_id: Option<i32>,
    pub supplier_name: String,
    pub order_date: NaiveDate,
    pub delivery_date: Option<NaiveDate>,
    pub status: PurchaseOrderStatus,
    pub total_amount: Option<rust_decimal::Decimal>,
    pub currency: String,
    pub notes: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::purchase_order_items::Entity")]
    PurchaseOrderItems,
    #[sea_orm(
        belongs_to = "super::suppliers::Entity",
        from = "Column::SupplierId",
        to = "super::suppliers::Column::Id"
    )]
    Supplier,
}

impl Related<super::purchase_order_items::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PurchaseOrderItems.def()
    }
}

impl Related<super::suppliers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Supplier.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreatePurchaseOrder {
    pub po_number: String,
    pub supplier_name: String,
    pub supplier_id: Option<i32>,
    pub order_date: NaiveDate,
    pub delivery_date: Option<NaiveDate>,
    pub status: PurchaseOrderStatus,
    pub total_amount: Option<rust_decimal::Decimal>,
    pub currency: String,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdatePurchaseOrder {
    pub po_number: Option<String>,
    pub supplier_name: Option<String>,
    pub supplier_id: Option<i32>,
    pub order_date: Option<NaiveDate>,
    pub delivery_date: Option<NaiveDate>,
    pub status: Option<PurchaseOrderStatus>,
    pub total_amount: Option<f64>,
    pub currency: Option<String>,
    pub notes: Option<String>,
}

// ========================================
// PurchaseOrderStatus enum (5 values)
// ========================================

/// Represents the status of a purchase order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "purchase_order_status_type")]
pub enum PurchaseOrderStatus {
    #[sea_orm(string_value = "open")]
    Open,
    #[sea_orm(string_value = "confirmed")]
    Confirmed,
    #[sea_orm(string_value = "received")]
    Received,
    #[sea_orm(string_value = "partial")]
    Partial,
    #[sea_orm(string_value = "cancelled")]
    Cancelled,
}

impl std::fmt::Display for PurchaseOrderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PurchaseOrderStatus::Open => write!(f, "open"),
            PurchaseOrderStatus::Confirmed => write!(f, "confirmed"),
            PurchaseOrderStatus::Received => write!(f, "received"),
            PurchaseOrderStatus::Partial => write!(f, "partial"),
            PurchaseOrderStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::str::FromStr for PurchaseOrderStatus {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "open" => Ok(PurchaseOrderStatus::Open),
            "confirmed" => Ok(PurchaseOrderStatus::Confirmed),
            "received" => Ok(PurchaseOrderStatus::Received),
            "partial" => Ok(PurchaseOrderStatus::Partial),
            "cancelled" => Ok(PurchaseOrderStatus::Cancelled),
            _ => Err(()),
        }
    }
}
