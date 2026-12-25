use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// A physical machine *instance* — one serial-numbered copy of an equipment type
/// placed at a work center/station. The type itself is an `assets` row carrying
/// `is_equipment` (e.g. "CNC Vertical Milling Center"); this row points at it via
/// `asset_id` and inherits its name, so several instances can share one type.
///
/// Parallel to `tools`, not a replacement: tools are hand tools shelved in a
/// cabinet, equipment is big fixed machinery a station is built around. Seeded by
/// `d20261224_041`, which replaces the old `work_station_assets` assignments.
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "equipment")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    /// FK to the machine-type asset; the asset's name *is* the machine name.
    pub asset_id: i32,
    /// Generated serial number (`EQ-0001`…), unique — never client-supplied.
    pub serial_number: String,
    pub description: Option<String>,
    /// The work center this machine lives in; NULL = unplaced.
    pub work_center_id: Option<i32>,
    /// The station it is installed at; NULL = unplaced. Placement records where
    /// the machine stands — it never consumes inventory, and any number of
    /// instances of one asset may be placed.
    pub work_station_id: Option<i32>,
    /// Offset inside the station, carried over from `work_station_assets` so the
    /// floor map keeps rendering it.
    pub pos_x: Option<f64>,
    pub pos_y: Option<f64>,
    /// The cage lot this machine is binned in — set when it is **not** placed at
    /// a station, so "unplaced" never reads as "missing" (m20261224_042).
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

impl ActiveModelBehavior for ActiveModel {}
