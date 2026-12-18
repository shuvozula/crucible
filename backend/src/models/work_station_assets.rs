use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// Equipment (an Asset) installed at a work station. `pos_x/pos_y` offset within
/// the station; NULL = frontend auto-grid. UNIQUE (work_station_id, asset_id).
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "work_station_assets")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub work_station_id: i32,
    pub asset_id: i32,
    pub pos_x: Option<i32>,
    pub pos_y: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::work_stations::Entity",
        from = "Column::WorkStationId",
        to = "super::work_stations::Column::Id"
    )]
    WorkStation,
    #[sea_orm(
        belongs_to = "super::assets::Entity",
        from = "Column::AssetId",
        to = "super::assets::Column::Id"
    )]
    Asset,
}

impl Related<super::work_stations::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkStation.def()
    }
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Asset.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}