use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// One lot / pallet / reel / bin of a part — the physical stock behind
/// `inventory`'s aggregate count. Many of these per asset, so unlike
/// `inventory` this table is *not* 1:1 with `assets`.
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "inventory_items")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    /// The part# this container holds. `inventory.asset_id` is UNIQUE, so this
    /// also identifies exactly one aggregate stock row.
    pub asset_id: i32,
    /// Count *in this container*, not the part's on-hand total — that lives on
    /// `inventory.quantity`.
    pub quantity: i32,
    /// Slice of this lot reserved for active work orders, so two orders cannot
    /// promise the same physical stock.
    pub quantity_allocated: i32,
    /// Barcode/RFID on the physical tote, pallet, reel or bin.
    pub license_plate_number: Option<String>,
    /// Groups items produced or received under the same conditions.
    pub lot_number: Option<String>,
    /// One specific physical unit. Nullable — a lot of counterscrews has none.
    /// The unique index is partial, so any number of unserialised lots coexist.
    pub serial_number: Option<String>,
    /// The vendor's own batch number for this receipt, for raw materials.
    pub supplier_lot_number: Option<String>,
    /// When the raw material or sub-assembly was originally produced.
    pub manufacture_date: Option<NaiveDateTime>,
    /// Past this the material can no longer be consumed without
    /// re-certification.
    pub expiration_date: Option<NaiveDateTime>,
    /// The work order that produced this WIP or finished good — the backward
    /// genealogy link. Null for stock received from a vendor rather than built.
    pub parent_work_order_id: Option<i32>,
    /// The cage lot this stock physically sits in. One cage lot belongs to at
    /// most one lot record (`uq_inventory_items_inventory_lot_id` enforces it);
    /// deleting the cage lot nulls this link and keeps the stock row.
    pub inventory_lot_id: Option<i32>,
    /// When this lot was received or produced. Unlike the aggregate row, that
    /// moment carries information.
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
        belongs_to = "super::work_orders::Entity",
        from = "Column::ParentWorkOrderId",
        to = "super::work_orders::Column::Id"
    )]
    ParentWorkOrder,
    #[sea_orm(
        belongs_to = "super::inventory_lots::Entity",
        from = "Column::InventoryLotId",
        to = "super::inventory_lots::Column::Id"
    )]
    InventoryLot,
}

impl Related<super::assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Asset.def()
    }
}

impl Related<super::work_orders::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ParentWorkOrder.def()
    }
}

impl Related<super::inventory_lots::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::InventoryLot.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}