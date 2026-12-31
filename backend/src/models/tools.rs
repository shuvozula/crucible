use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// A physical tool *instance* — one serial-numbered copy of a tool type
/// assigned to a work center. The type itself is an `assets` row (one asset
/// per type, e.g. "Calibrated torque driver"); this row points at it via
/// `asset_id` and inherits its name. Instances are seeded from the steps'
/// `required_tools` (`d20261220_037`), plus the curated common-tool list and
/// one spare of each specialty tool a center over, each with a generated
/// serial number and shelved in a cabinet, so the instruction page resolves a
/// step's tool bubble to the instance assigned to that step's center.
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "tools")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    /// FK to the tool-type asset; the asset's name *is* the tool name.
    pub asset_id: i32,
    /// Generated serial number (`SN-0001`…), unique — never client-supplied.
    pub serial_number: String,
    pub description: Option<String>,
    /// The work center this instance lives in; NULL = Unassigned (create-time only).
    pub work_center_id: Option<i32>,
    /// The cabinet (`work_stations.is_cabinet`) it is shelved in — the closet the
    /// Tools page focuses. NULL = unshelved; a center's first cabinet also lists
    /// those, so deleting a cabinet can never hide a tool.
    pub work_station_id: Option<i32>,
    /// The cage lot this tool is binned in — set when it is **not** shelved in a
    /// cabinet, so "unshelved" never reads as "missing" (m20261224_042).
    pub inventory_lot_id: Option<i32>,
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
        belongs_to = "super::inventory_lots::Entity",
        from = "Column::InventoryLotId",
        to = "super::inventory_lots::Column::Id"
    )]
    InventoryLot,
    #[sea_orm(
        belongs_to = "super::work_centers::Entity",
        from = "Column::WorkCenterId",
        to = "super::work_centers::Column::Id"
    )]
    WorkCenter,
    #[sea_orm(
        belongs_to = "super::work_stations::Entity",
        from = "Column::WorkStationId",
        to = "super::work_stations::Column::Id"
    )]
    WorkStation,
    #[sea_orm(has_many = "super::step_tools::Entity")]
    StepTools,
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Asset.def()
    }
}

impl Related<super::inventory_lots::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::InventoryLot.def()
    }
}

impl Related<super::work_centers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkCenter.def()
    }
}

impl Related<super::work_stations::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkStation.def()
    }
}

impl Related<super::step_tools::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::StepTools.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}