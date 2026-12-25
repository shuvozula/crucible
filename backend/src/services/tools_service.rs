use crate::models::assets::{
    ActiveModel as AssetActiveModel, Column as AssetColumn, Entity as Asset,
};
use crate::models::inventory_lots::Entity as InventoryLot;
use crate::models::tools::{ActiveModel, Column, Entity as Tool, Model as ToolModel};
use crate::models::unit_of_measures::{Column as UomColumn, Entity as Uom};
use crate::models::work_stations::{Column as StationColumn, Entity as Station};
use sea_orm::*;
use serde::Serialize;

/// A tool instance with its tool-type (asset) name joined in, so display and
/// WI resolution use the type name without the client re-fetching assets.
#[derive(Serialize)]
pub struct ToolRow {
    #[serde(flatten)]
    pub tool: ToolModel,
    pub asset_name: String,
    /// The bin an unshelved tool is stored in, resolved from
    /// `tools.inventory_lot_id`. `None` for a tool in a cabinet and for one that
    /// was never binned — every seeded tool is shelved, so this is always None.
    pub lot_number: Option<String>,
}

/**
Retrieves all tool instances with their tool-type (asset) name joined in,
ordered by type name then serial number.

The instruction page resolves tool bubbles against this list client-side, so
there is no per-id getter — the registry is small and fetched whole.

# Args
* `db` - Database connection

# Returns
* `Result<Vec<ToolRow>>` - Tool instances with their type name, or db error

# Errors
* Returns DbErr if the database query fails
*/
pub async fn get_all_tools(db: &DatabaseConnection) -> Result<Vec<ToolRow>, DbErr> {
    let rows = Tool::find()
        .find_also_related(Asset)
        .find_also_related(InventoryLot)
        .order_by(AssetColumn::Name, Order::Asc)
        .order_by(Column::SerialNumber, Order::Asc)
        .all(db)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(tool, asset, lot)| ToolRow {
            tool,
            asset_name: asset.map(|a| a.name).unwrap_or_default(),
            lot_number: lot.map(|l| l.lot_number),
        })
        .collect())
}

/**
Creates a tool instance: find-or-creates the tool-type asset by name, then
inserts. The serial number is left unset so the column DEFAULT draws it from
`tool_serial_seq` — never client-supplied. `id` and the audit timestamps come
from the DB — the work-orders create precedent.

# Args
* `db` - Database connection
* `name` - Tool-type name; find-or-creates the asset
* `description` - Optional description
* `work_center_id` - Placement center; None = Unassigned
* `work_station_id` - Cabinet it is shelved in; None falls back to the
  center's first cabinet
* `inventory_lot_id` - Cage lot it is binned in when no center was named

# Errors
* Returns DbErr if the database query fails
*/
pub async fn create_tool(
    db: &DatabaseConnection,
    name: &str,
    description: Option<String>,
    work_center_id: Option<i32>,
    work_station_id: Option<i32>,
    inventory_lot_id: Option<i32>,
) -> Result<ToolRow, DbErr> {
    let asset_id = find_or_create_tooling_asset(db, name).await?;
    // Shelving defaults to the center's first cabinet: an unshelved tool shows
    // in no cabinet panel, and the New-Tool dialog has no picker to offer one.
    let work_station_id = match work_station_id {
        Some(id) => Some(id),
        None => first_cabinet(db, work_center_id).await?,
    };
    let tool = ActiveModel {
        asset_id: Set(asset_id),
        description: Set(description),
        work_center_id: Set(work_center_id),
        work_station_id: Set(work_station_id),
        inventory_lot_id: Set(inventory_lot_id),
        ..Default::default()
    }
    .insert(db)
    .await?;
    // Resolved, not hardcoded: the page appends this row to its list, and an
    // unassigned tool's bin has to show there without a second fetch.
    let lot_number = match inventory_lot_id {
        Some(id) => crate::services::inventory_lot_service::get_inventory_lot_by_id(db, id).await?.map(|l| l.lot_number),
        None => None,
    };
    Ok(ToolRow {
        tool,
        asset_name: name.to_string(),
        lot_number,
    })
}

/// The center's first cabinet — the shelving default on create, and the panel
/// that also lists a center's unshelved tools. None when no center was named or
/// the center has no cabinet.
///
/// Ordered by id, not code: `get_work_stations_by_center` is id-ordered and the
/// Work-Centers page takes its "first cabinet" from that list, so a different
/// rule here would shelve a new tool in a closet the panel does not treat as
/// the center's.
async fn first_cabinet(
    db: &DatabaseConnection,
    work_center_id: Option<i32>,
) -> Result<Option<i32>, DbErr> {
    let Some(center_id) = work_center_id else {
        return Ok(None);
    };
    Ok(Station::find()
        .filter(StationColumn::WorkCenterId.eq(center_id))
        .filter(StationColumn::IsCabinet.eq(true))
        .order_by(StationColumn::Id, Order::Asc)
        .one(db)
        .await?
        .map(|s| s.id))
}

/// Find-or-create the tool-type asset for a name. Reuses any existing asset
/// with the exact name first (a machine asset may already carry the phrase —
/// e.g. "CNC mill" — and its page is the right link target); otherwise
/// inserts one categorized `Tooling` with a generated `TOOL-NNN` code, EA
/// unit, and the schema's default status/procurement.
async fn find_or_create_tooling_asset(db: &DatabaseConnection, name: &str) -> Result<i32, DbErr> {
    if let Some(asset) = Asset::find()
        .filter(AssetColumn::Name.eq(name))
        .order_by(AssetColumn::Id, Order::Asc)
        .one(db)
        .await?
    {
        return Ok(asset.id);
    }
    let uom = Uom::find()
        .filter(UomColumn::Code.eq("EA"))
        .one(db)
        .await?
        .ok_or_else(|| DbErr::Custom("unit of measure 'EA' not found".to_string()))?;
    let tooling_count = Asset::find()
        .filter(AssetColumn::Category.eq("Tooling"))
        .all(db)
        .await?
        .len();
    let asset = AssetActiveModel {
        asset_code: Set(format!("TOOL-{:03}", tooling_count + 1)),
        name: Set(name.to_string()),
        category: Set(Some("Tooling".to_string())),
        unit_of_measure_id: Set(uom.id),
        ..Default::default()
    }
    .insert(db)
    .await?;
    Ok(asset.id)
}