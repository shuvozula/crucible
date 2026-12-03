use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::{entity::prelude::*, sea_query::value::prelude::rust_decimal};

/// Manufacturing order status values matching the PostgreSQL `manufacturing_order_status_type` ENUM.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "manufacturing_order_status_type")]
pub enum ManufacturingOrderStatus {
    #[sea_orm(string_value = "pending")]
    Pending,
    #[sea_orm(string_value = "approved")]
    Approved,
    #[sea_orm(string_value = "in_progress")]
    InProgress,
    #[sea_orm(string_value = "completed")]
    Completed,
    #[sea_orm(string_value = "cancelled")]
    Cancelled,
}

impl std::fmt::Display for ManufacturingOrderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ManufacturingOrderStatus::Pending => write!(f, "pending"),
            ManufacturingOrderStatus::Approved => write!(f, "approved"),
            ManufacturingOrderStatus::InProgress => write!(f, "in_progress"),
            ManufacturingOrderStatus::Completed => write!(f, "completed"),
            ManufacturingOrderStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::str::FromStr for ManufacturingOrderStatus {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pending" => Ok(ManufacturingOrderStatus::Pending),
            "approved" => Ok(ManufacturingOrderStatus::Approved),
            "in_progress" => Ok(ManufacturingOrderStatus::InProgress),
            "completed" => Ok(ManufacturingOrderStatus::Completed),
            "cancelled" => Ok(ManufacturingOrderStatus::Cancelled),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "manufacturing_orders")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = true)]
    pub id: i32,
    pub mo_number: String,
    pub work_order_id: Option<i32>,
    pub product_id: Option<i32>,
    pub asset_id: Option<i32>,
    pub quantity: rust_decimal::Decimal,
    pub status: ManufacturingOrderStatus,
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

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::work_orders::Entity",
        from = "Column::WorkOrderId",
        to = "super::work_orders::Column::Id"
    )]
    WorkOrder,
    #[sea_orm(
        belongs_to = "super::assets::Entity",
        from = "Column::AssetId",
        to = "super::assets::Column::Id"
    )]
    Asset,
    #[sea_orm(
        belongs_to = "super::work_centers::Entity",
        from = "Column::WorkCenterId",
        to = "super::work_centers::Column::Id"
    )]
    WorkCenter,
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::AssignedTo",
        to = "super::users::Column::Id"
    )]
    AssignedUser,
    #[sea_orm(
        has_many = "super::production_runs::Entity",
        from = "Column::Id",
        to = "super::production_runs::Column::ManufacturingOrderId"
    )]
    ProductionRuns,
    #[sea_orm(
        belongs_to = "super::products::Entity",
        from = "Column::ProductId",
        to = "super::products::Column::Id"
    )]
    Product,
}

impl Related<super::work_orders::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkOrder.def()
    }
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Asset.def()
    }
}

impl Related<super::work_centers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkCenter.def()
    }
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::AssignedUser.def()
    }
}

impl Related<super::production_runs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ProductionRuns.def()
    }
}

impl Related<super::products::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Product.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateManufacturingOrder {
    pub mo_number: String,
    pub work_order_id: Option<i32>,
    pub asset_id: Option<i32>,
    pub quantity: rust_decimal::Decimal,
    pub status: ManufacturingOrderStatus,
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
    pub quantity: Option<rust_decimal::Decimal>,
    pub status: Option<ManufacturingOrderStatus>,
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub actual_start_date: Option<NaiveDateTime>,
    pub actual_end_date: Option<NaiveDateTime>,
    pub work_center_id: Option<i32>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
}
