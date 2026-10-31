use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "mbom_items")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i32,
    pub mbom_id: i32,
    pub component_asset_id: Option<i32>,
    pub quantity: f64,
    pub unit_of_measure: Option<String>,
    pub bom_level: i32,
    pub sequence_number: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_one = "super::mboms::Entity")]
    Mbom,
    #[sea_orm(has_one = "super::assets::Entity")]
    ComponentAsset,
}

impl Related<super::mboms::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Mbom.def()
    }
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ComponentAsset.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateMbomItem {
    pub mbom_id: i32,
    pub component_asset_id: Option<i32>,
    pub quantity: f64,
    pub unit_of_measure: Option<String>,
    pub bom_level: i32,
    pub sequence_number: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateMbomItem {
    pub mbom_id: Option<i32>,
    pub component_asset_id: Option<i32>,
    pub quantity: Option<f64>,
    pub unit_of_measure: Option<String>,
    pub bom_level: Option<i32>,
    pub sequence_number: Option<i32>,
    pub notes: Option<String>,
}