use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// A furniture/equipment bay inside a work center (spec §3/§5.2).
/// `kind` is a plain VARCHAR (desk|bench|table|machine|stand|hood) — no PG ENUM
/// (project memory `pg-enum-type-cast-fix`). The bay footprint is an absolute
/// canvas polygon (round 4.5: any shape — U-shaped bays included — not a
/// pos/size rect).
// `Eq` is dropped because `shape: serde_json::Value` does not implement it.
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "work_stations")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub work_center_id: i32,
    /// Globally unique, required on create (cages pattern, spec §2 decision 8).
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub kind: String,
    /// Footprint polygon `[[x,y],...]` in absolute integer canvas px. The DB
    /// column is `geometry(Polygon, 0)`, which SeaORM cannot map, so this field
    /// is **not a column**: the service fills it from raw SQL
    /// (`work_stations_service::shape_map`) and writes via `set_work_station_shape`.
    #[sea_orm(ignore)]
    pub shape: serde_json::Value,
    pub is_active: bool,
    /// Tool-cabinet discriminator (m038, spec 2026-12-20 round 3c): cabinets
    /// are `work_stations` rows; station-specific pickers exclude them.
    pub is_cabinet: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::work_centers::Entity",
        from = "Column::WorkCenterId",
        to = "super::work_centers::Column::Id"
    )]
    WorkCenter,
    #[sea_orm(has_many = "super::work_station_assets::Entity")]
    StationAssets,
}

impl Related<super::work_centers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkCenter.def()
    }
}

impl Related<super::work_station_assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::StationAssets.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}