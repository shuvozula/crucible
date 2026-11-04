use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::{entity::prelude::*, sea_query::value::prelude::rust_decimal};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "purchase_orders")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i32,
    pub po_number: String,
    pub supplier_name: String,
    pub supplier_id: Option<i32>,
    pub order_date: chrono::NaiveDate,
    pub delivery_date: Option<chrono::NaiveDate>,
    pub status: String, // 'pending', 'approved', 'in_progress', 'received', 'cancelled'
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
    pub order_date: chrono::NaiveDate,
    pub delivery_date: Option<chrono::NaiveDate>,
    pub status: String,
    pub total_amount: Option<rust_decimal::Decimal>,
    pub currency: String,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdatePurchaseOrder {
    pub po_number: Option<String>,
    pub supplier_name: Option<String>,
    pub supplier_id: Option<i32>,
    pub order_date: Option<chrono::NaiveDate>,
    pub delivery_date: Option<chrono::NaiveDate>,
    pub status: Option<String>,
    pub total_amount: Option<f64>,
    pub currency: Option<String>,
    pub notes: Option<String>,
}
