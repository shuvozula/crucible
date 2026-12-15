use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// A lot number that exists inside one cage — physical identity + location,
/// no quantity. Counts and shelf life live solely in `inventory_items`;
/// assigning a cage lot to a lot record is what connects the two.
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "inventory_lots")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    /// The cage this lot lives in. `uq_inventory_lots_cage_lot` makes the
    /// (cage, number) pair unique; the same number may exist in two cages.
    pub cage_id: i32,
    pub lot_number: String,
    /// Position relative to the parent cage on the CageLotMap canvas; NULL =
    /// never placed (stacked inside the cage). See `m20261213_023`.
    pub pos_x: Option<i32>,
    pub pos_y: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::cages::Entity",
        from = "Column::CageId",
        to = "super::cages::Column::Id"
    )]
    Cage,
    #[sea_orm(has_many = "super::inventory_items::Entity")]
    InventoryItems,
}

impl Related<super::cages::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Cage.def()
    }
}

impl Related<super::inventory_items::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::InventoryItems.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
