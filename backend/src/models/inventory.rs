use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "inventory")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    /// 1:1 — `uq_inventory_asset_id` guarantees at most one stock row per asset.
    pub asset_id: i32,
    /// On-hand count. Integer end to end, matching `xbom_items.quantity`:
    /// a count is a count. See `m20261212_016` for the fractional-material
    /// limitation and how to lift it.
    pub quantity: i32,
    /// Slice of `quantity` reserved for active work orders, so two orders cannot
    /// promise the same stock. `quantity - quantity_allocated` is what is still
    /// free to commit; `api/inventory.rs` derives that figure rather than
    /// storing a third number.
    pub quantity_allocated: i32,
    /// When this count was last set. There is no `created_at`: a row derived
    /// from an asset claim carries no information about its own birth.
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
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Asset.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}