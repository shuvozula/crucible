use crate::models::assets::{Column as AssetColumn, Entity as Asset, Model as AssetModel};
use crate::models::equipment::{ActiveModel, Column, Entity as Equipment, Model as EquipmentModel};
use crate::models::inventory_lots::{Entity as InventoryLot, Model as InventoryLotModel};
use sea_orm::*;
use serde::Serialize;

/// An equipment instance with its machine-type asset joined in, so the registry
/// page and the station drawer display the type without re-fetching assets.
#[derive(Serialize)]
pub struct EquipmentRow {
    #[serde(flatten)]
    pub equipment: EquipmentModel,
    pub asset_code: String,
    pub asset_name: String,
    /// The bin an unplaced machine is stored in, resolved from
    /// `equipment.inventory_lot_id`. `None` for a placed machine (it stands at a
    /// station, not in a cage) and for one that was never binned.
    pub lot_number: Option<String>,
}

/**
Retrieves every equipment instance with its machine-type asset joined in,
ordered by asset name then serial number.

The WorkCenters drawer filters this list client-side for unplaced instances, so
there is no filter parameter — at registry size the whole list is fetched.

# Args
* `db` - Database connection

# Returns
* `Result<Vec<EquipmentRow>>` - Instances with their type joined in, or db error

# Errors
* Returns DbErr if the database query fails
*/
pub async fn get_all_equipment(db: &DatabaseConnection) -> Result<Vec<EquipmentRow>, DbErr> {
    let rows = Equipment::find()
        .find_also_related(Asset)
        .find_also_related(InventoryLot)
        .order_by(AssetColumn::Name, Order::Asc)
        .order_by(Column::SerialNumber, Order::Asc)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(row_from_join).collect())
}

/**
Fetches one equipment instance by id, with its machine-type asset joined in.

# Args
* `db` - Database connection
* `id` - The equipment row id

# Returns
* `Result<Option<EquipmentRow>>` - The instance, or None when no row carries that id
*/
pub async fn get_equipment_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<EquipmentRow>, DbErr> {
    Equipment::find_by_id(id)
        .find_also_related(Asset)
        .find_also_related(InventoryLot)
        .one(db)
        .await
        .map(|found| found.map(row_from_join))
}

/**
Creates an equipment instance of an existing machine-type asset.

The asset must already exist (the API 422s otherwise) — unlike `create_tool`
there is no find-or-create by name, because an equipment type has to carry
`is_equipment` and a name-minted asset would not. The serial number is left unset
so the column DEFAULT draws it from `equipment_serial_seq`; `id` and the audit
timestamps come from the DB.

# Args
* `db` - Database connection
* `asset_id` - The machine-type asset this instance is a copy of
* `description` - Optional description
* `work_center_id` - Placement center; None = unplaced
* `work_station_id` - Station it is installed at; None = unplaced
* `pos_x`, `pos_y` - Optional offset inside the station
* `inventory_lot_id` - Cage lot it is binned in when unplaced (the API 422s a
  row that is neither placed nor binned, so this is not optional in effect)

# Errors
* Returns DbErr if the database query fails
*/
#[allow(clippy::too_many_arguments)]
pub async fn create_equipment(
    db: &DatabaseConnection,
    asset_id: i32,
    description: Option<String>,
    work_center_id: Option<i32>,
    work_station_id: Option<i32>,
    pos_x: Option<f64>,
    pos_y: Option<f64>,
    inventory_lot_id: Option<i32>,
) -> Result<EquipmentRow, DbErr> {
    let row = ActiveModel {
        asset_id: Set(asset_id),
        description: Set(description),
        work_center_id: Set(work_center_id),
        work_station_id: Set(work_station_id),
        pos_x: Set(pos_x),
        pos_y: Set(pos_y),
        inventory_lot_id: Set(inventory_lot_id),
        ..Default::default()
    }
    .insert(db)
    .await?;
    get_equipment_by_id(db, row.id)
        .await?
        .ok_or_else(|| DbErr::Custom(format!("equipment {} vanished on insert", row.id)))
}

/**
Saves a merged equipment instance — the caller builds the `ActiveModel` from the
stored row so an absent field keeps its value.

# Args
* `db` - Database connection
* `active` - The merged active model

# Errors
* Returns DbErr if the database query fails
*/
pub async fn update_equipment(db: &DatabaseConnection, active: &ActiveModel) -> Result<EquipmentRow, DbErr> {
    let row = active.clone().update(db).await?;
    get_equipment_by_id(db, row.id).await.map(|found| {
        found.unwrap_or(EquipmentRow {
            equipment: row,
            asset_code: String::new(),
            asset_name: String::new(),
            lot_number: None,
        })
    })
}

/**
Deletes one equipment instance.

# Args
* `db` - Database connection
* `id` - The equipment row id

# Returns
* `Result<bool>` - True when a row was deleted, false when no row carried that id
*/
pub async fn delete_equipment(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = Equipment::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}

/// Shapes one joined `(instance, asset)` pair into an `EquipmentRow`. The asset is
/// never NULL in practice (`asset_id` is NOT NULL), but the join is an Option and
/// an empty string beats a panic on a row whose asset was deleted underneath.
fn row_from_join(
    (equipment, asset, lot): (EquipmentModel, Option<AssetModel>, Option<InventoryLotModel>),
) -> EquipmentRow {
    EquipmentRow {
        equipment,
        asset_code: asset.as_ref().map(|a| a.asset_code.clone()).unwrap_or_default(),
        asset_name: asset.as_ref().map(|a| a.name.clone()).unwrap_or_default(),
        lot_number: lot.map(|l| l.lot_number),
    }
}
