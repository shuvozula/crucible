use serde::{Deserialize, Serialize};
use chrono::{NaiveDate, NaiveDateTime};
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "work_instructions")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub asset_id: Option<i32>,
    pub product_id: Option<i32>,
    pub version: String,
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub status: WorkInstructionStatus,
    /// Set when a work order attaches this catalog instruction (m033). The
    /// legacy singular `work_orders.work_instruction_id` stays untouched.
    pub work_order_id: Option<i32>,
    pub created_by: Option<i32>,
    pub approved_by: Option<i32>,
    pub approved_at: Option<NaiveDateTime>,
    pub effective_date: Option<NaiveDate>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    /// The catalog instruction a work order attached (FK in DDL since m033 —
    /// the model just never declared it; tech-debt pay-down, spec 2026-12-26).
    #[sea_orm(
        belongs_to = "super::work_orders::Entity",
        from = "Column::WorkOrderId",
        to = "super::work_orders::Column::Id"
    )]
    WorkOrder,
}

impl Related<super::work_orders::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkOrder.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

// ========================================
// WorkInstructionStatus enum (3 values)
// ========================================

/// Mirrors `work_instruction_status_type` (m001): draft → approved, with
/// obsolete retiring a revision. The Work-Orders approval gate treats
/// approved as the only clearing status; draft/obsolete block. The PG enum
/// still carries a legacy `active` value (PG cannot drop enum values), but
/// this Rust enum no longer models it — a wire `active` is a readable 422.
/// `rename_all = "snake_case"` keeps the JSON wire shape aligned with the DB
/// values and the frontend status bubbles (house pattern: WorkOrderStatus).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[serde(rename_all = "snake_case")]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "work_instruction_status_type")]
pub enum WorkInstructionStatus {
    #[sea_orm(string_value = "draft")]
    Draft,
    #[sea_orm(string_value = "approved")]
    Approved,
    #[sea_orm(string_value = "obsolete")]
    Obsolete,
}

impl std::fmt::Display for WorkInstructionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkInstructionStatus::Draft => write!(f, "draft"),
            WorkInstructionStatus::Approved => write!(f, "approved"),
            WorkInstructionStatus::Obsolete => write!(f, "obsolete"),
        }
    }
}

impl std::str::FromStr for WorkInstructionStatus {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "draft" => Ok(WorkInstructionStatus::Draft),
            "approved" => Ok(WorkInstructionStatus::Approved),
            "obsolete" => Ok(WorkInstructionStatus::Obsolete),
            _ => Err(()),
        }
    }
}