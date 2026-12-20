use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "work_orders")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub work_order_number: String,
    pub work_instruction_id: Option<i32>,
    pub work_center_id: Option<i32>,
    pub product_id: Option<i32>,
    pub asset_id: Option<i32>,
    pub quantity: rust_decimal::Decimal,
    pub priority: String,
    pub status: WorkOrderStatus,
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub actual_start_date: Option<NaiveDateTime>,
    pub actual_end_date: Option<NaiveDateTime>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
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
        belongs_to = "super::products::Entity",
        from = "Column::ProductId",
        to = "super::products::Column::Id"
    )]
    Product,
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::AssignedTo",
        to = "super::users::Column::Id"
    )]
    Assignee,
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

impl Related<super::products::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Product.def()
    }
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Assignee.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateWorkOrder {
    pub work_order_number: String,
    pub asset_id: Option<i32>,
    pub product_id: Option<i32>,
    pub quantity: rust_decimal::Decimal,
    pub priority: String,
    pub status: WorkOrderStatus,
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateWorkOrder {
    pub work_order_number: Option<String>,
    pub asset_id: Option<i32>,
    pub quantity: Option<rust_decimal::Decimal>,
    pub priority: Option<String>,
    pub status: Option<WorkOrderStatus>,
    pub planned_start_date: Option<chrono::NaiveDate>,
    pub planned_end_date: Option<chrono::NaiveDate>,
    pub actual_start_date: Option<NaiveDateTime>,
    pub actual_end_date: Option<NaiveDateTime>,
    pub assigned_to: Option<i32>,
    pub notes: Option<String>,
}

// ========================================
// WorkOrderStatus enum (9 values)
// ========================================

/// Represents the status of a work order. The six production lanes
/// (todo → in_progress → quality_tests → completed, plus the exception lanes
/// non_conformance and rework) drive the Work-Orders board; pending/approved/
/// cancelled are legacy pre-production states.
/// `rename_all = "snake_case"` keeps the JSON wire shape aligned with the DB
/// values and the frontend STATUS_COLORS keys (house pattern: AssetStatus).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[serde(rename_all = "snake_case")]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "work_order_status_type")]
pub enum WorkOrderStatus {
    #[sea_orm(string_value = "pending")]
    Pending,
    #[sea_orm(string_value = "approved")]
    Approved,
    #[sea_orm(string_value = "todo")]
    Todo,
    #[sea_orm(string_value = "in_progress")]
    InProgress,
    #[sea_orm(string_value = "non_conformance")]
    NonConformance,
    #[sea_orm(string_value = "rework") ]
    Rework,
    #[sea_orm(string_value = "quality_tests")]
    QualityTests,
    #[sea_orm(string_value = "completed")]
    Completed,
    #[sea_orm(string_value = "cancelled")]
    Cancelled,
}

impl std::fmt::Display for WorkOrderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkOrderStatus::Pending => write!(f, "pending"),
            WorkOrderStatus::Approved => write!(f, "approved"),
            WorkOrderStatus::Todo => write!(f, "todo"),
            WorkOrderStatus::InProgress => write!(f, "in_progress"),
            WorkOrderStatus::NonConformance => write!(f, "non_conformance"),
            WorkOrderStatus::Rework => write!(f, "rework"),
            WorkOrderStatus::QualityTests => write!(f, "quality_tests"),
            WorkOrderStatus::Completed => write!(f, "completed"),
            WorkOrderStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::str::FromStr for WorkOrderStatus {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pending" => Ok(WorkOrderStatus::Pending),
            "approved" => Ok(WorkOrderStatus::Approved),
            "todo" => Ok(WorkOrderStatus::Todo),
            "in_progress" => Ok(WorkOrderStatus::InProgress),
            "non_conformance" => Ok(WorkOrderStatus::NonConformance),
            "rework" => Ok(WorkOrderStatus::Rework),
            "quality_tests" => Ok(WorkOrderStatus::QualityTests),
            "completed" => Ok(WorkOrderStatus::Completed),
            "cancelled" => Ok(WorkOrderStatus::Cancelled),
            _ => Err(()),
        }
    }
}
