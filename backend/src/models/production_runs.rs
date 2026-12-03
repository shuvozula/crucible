use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::{entity::prelude::*, sea_query::value::prelude::rust_decimal};

/// Production run status values matching the PostgreSQL `production_run_status_type` ENUM.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "production_run_status_type")]
pub enum ProductionRunStatus {
    #[sea_orm(string_value = "planned")]
    Planned,
    #[sea_orm(string_value = "in_progress")]
    InProgress,
    #[sea_orm(string_value = "completed")]
    Completed,
    #[sea_orm(string_value = "cancelled")]
    Cancelled,
}

impl std::fmt::Display for ProductionRunStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProductionRunStatus::Planned => write!(f, "planned"),
            ProductionRunStatus::InProgress => write!(f, "in_progress"),
            ProductionRunStatus::Completed => write!(f, "completed"),
            ProductionRunStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::str::FromStr for ProductionRunStatus {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "planned" => Ok(ProductionRunStatus::Planned),
            "in_progress" => Ok(ProductionRunStatus::InProgress),
            "completed" => Ok(ProductionRunStatus::Completed),
            "cancelled" => Ok(ProductionRunStatus::Cancelled),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "production_runs")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub manufacturing_order_id: Option<i32>,
    pub work_center_id: Option<i32>,
    pub operator_id: Option<i32>,
    pub start_time: Option<NaiveDateTime>,
    pub end_time: Option<NaiveDateTime>,
    pub actual_quantity: Option<rust_decimal::Decimal>,
    pub status: ProductionRunStatus,
    pub notes: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::manufacturing_orders::Entity",
        from = "Column::ManufacturingOrderId",
        to = "super::manufacturing_orders::Column::Id"
    )]
    ManufacturingOrder,
    #[sea_orm(
        belongs_to = "super::work_centers::Entity",
        from = "Column::WorkCenterId",
        to = "super::work_centers::Column::Id"
    )]
    WorkCenter,
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::OperatorId",
        to = "super::users::Column::Id"
    )]
    Operator,
}

impl Related<super::manufacturing_orders::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ManufacturingOrder.def()
    }
}

impl Related<super::work_centers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkCenter.def()
    }
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Operator.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateProductionRun {
    pub manufacturing_order_id: Option<i32>,
    pub work_center_id: Option<i32>,
    pub operator_id: Option<i32>,
    pub start_time: Option<NaiveDateTime>,
    pub end_time: Option<NaiveDateTime>,
    pub actual_quantity: Option<rust_decimal::Decimal>,
    pub status: ProductionRunStatus,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateProductionRun {
    pub manufacturing_order_id: Option<i32>,
    pub work_center_id: Option<i32>,
    pub operator_id: Option<i32>,
    pub start_time: Option<NaiveDateTime>,
    pub end_time: Option<NaiveDateTime>,
    pub actual_quantity: Option<f64>,
    pub status: Option<ProductionRunStatus>,
    pub notes: Option<String>,
}
