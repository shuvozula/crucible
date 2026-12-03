use serde::{Deserialize, Serialize};
use chrono::NaiveDate;
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "quality_control_records")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub production_run_id: Option<i32>,
    pub asset_id: Option<i32>,
    pub product_id: Option<i32>,
    pub supplier_id: Option<i32>,
    pub inspection_date: NaiveDate,
    pub inspector_id: Option<i32>,
    pub status: QualityControlStatus,
    pub findings: Option<String>,
    pub corrective_actions: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::production_runs::Entity",
        from = "Column::ProductionRunId",
        to = "super::production_runs::Column::Id"
    )]
    ProductionRun,
    #[sea_orm(
        belongs_to = "super::assets::Entity",
        from = "Column::AssetId",
        to = "super::assets::Column::Id"
    )]
    Asset,
    #[sea_orm(
        belongs_to = "super::products::Entity",
        from = "Column::ProductId",
        to = "super::products::Column::Id"
    )]
    Product,
    #[sea_orm(
        belongs_to = "super::suppliers::Entity",
        from = "Column::SupplierId",
        to = "super::suppliers::Column::Id"
    )]
    Supplier,
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::InspectorId",
        to = "super::users::Column::Id"
    )]
    User,
}

impl Related<super::production_runs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ProductionRun.def()
    }
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Asset.def()
    }
}

impl Related<super::products::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Product.def()
    }
}

impl Related<super::suppliers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Supplier.def()
    }
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::User.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

// ========================================
// QualityControlStatus enum (3 values)
// ========================================

/// Quality control record status values matching the PostgreSQL `quality_control_status_type` ENUM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "quality_control_status_type")]
pub enum QualityControlStatus {
    #[sea_orm(string_value = "pending")]
    Pending,
    #[sea_orm(string_value = "passed")]
    Passed,
    #[sea_orm(string_value = "failed")]
    Failed,
}
