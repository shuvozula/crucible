use crate::models::xboms::{ActiveModel, Entity as Xbom, Model as XbomModel, Column};
use rust_decimal::Decimal;
use sea_orm::*;
use std::collections::HashMap;

/**
Retrieves all XBOMs from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<XbomModel>>` - Vector of all XBOMs or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_xboms(db: &DatabaseConnection) -> Result<Vec<XbomModel>, DbErr> {
    Xbom::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves the XBOMs no asset has claimed yet.

A BOM with `asset_id` set belongs to that asset alone — `uq_xboms_asset_id`
makes that a schema fact. This is the pool every "attach a BOM" picker offers.

# Args
* `db` - Database connection

# Returns
* `Result<Vec<XbomModel>>` - Vector of unclaimed XBOMs or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_available_xboms(db: &DatabaseConnection) -> Result<Vec<XbomModel>, DbErr> {
    Xbom::find()
        .filter(Column::AssetId.is_null())
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await
}

/**
Retrieves an XBOM by ID from the database

# Args
* `db` - Database connection
* `id` - XBOM ID to retrieve

# Returns
* `Result<Option<XbomModel>>` - XBOM if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_xbom_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<XbomModel>, DbErr> {
    Xbom::find_by_id(id)
        .one(db)
        .await
}

/**
Counts the BOMs whose subject asset is `asset_id`.

Used to decide whether an asset may leave the Draft/Design stage — an asset
past design must be the subject of at least one BOM.

# Args
* `db` - Database connection
* `asset_id` - Asset id to check

# Returns
* `Result<u64>` - Number of XBOMs linked to this asset, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn count_xboms_for_asset(db: &DatabaseConnection, asset_id: i32) -> Result<u64, DbErr> {
    Xbom::find()
        .filter(Column::AssetId.eq(asset_id))
        .count(db)
        .await
}

/**
Finds the single BOM that owns `asset_id`, if any.

Backs the 422 that stops one asset's BOM being handed to another: an asset may
own at most one BOM, so claiming an asset that already answers to one is a
conflict rather than a reassignment.

# Args
* `db` - Database connection
* `asset_id` - Asset id to look up

# Returns
* `Result<Option<XbomModel>>` - The owning XBOM, None if the asset is unclaimed, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn find_xbom_for_asset(db: &DatabaseConnection, asset_id: i32) -> Result<Option<XbomModel>, DbErr> {
    Xbom::find()
        .filter(Column::AssetId.eq(asset_id))
        .one(db)
        .await
}

/**
Creates a new XBOM in the database

# Args
* `db` - Database connection
* `xbom_data` - Data for creating a new XBOM

# Returns
* `Result<XbomModel>` - The created XBOM or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_xbom(db: &DatabaseConnection, xbom_data: &ActiveModel) -> Result<XbomModel, DbErr> {
    xbom_data.clone().insert(db).await
}

/**
Updates an existing XBOM in the database

# Args
* `db` - Database connection
* `id` - XBOM ID to update
* `xbom_data` - Data for updating the XBOM

# Returns
* `Result<Option<XbomModel>>` - Updated XBOM if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_xbom(db: &DatabaseConnection, id: i32, xbom_data: &ActiveModel) -> Result<Option<XbomModel>, DbErr> {
    let xbom = Xbom::find_by_id(id).one(db).await?;

    if let Some(xbom) = xbom {
        // Update the existing XBOM
        let mut xbom_model: ActiveModel = xbom.into();

        // Copy values from xbom_data to xbom_model
        if let ActiveValue::Set(asset_id) = &xbom_data.asset_id {
            xbom_model.asset_id = ActiveValue::Set(asset_id.clone());
        }
        if let ActiveValue::Set(product_id) = &xbom_data.product_id {
            xbom_model.product_id = ActiveValue::Set(product_id.clone());
        }
        if let ActiveValue::Set(version) = &xbom_data.version {
            xbom_model.version = ActiveValue::Set(version.clone());
        }
        if let ActiveValue::Set(name) = &xbom_data.name {
            xbom_model.name = ActiveValue::Set(name.clone());
        }
        if let ActiveValue::Set(description) = &xbom_data.description {
            xbom_model.description = ActiveValue::Set(description.clone());
        }
        if let ActiveValue::Set(effective_date) = &xbom_data.effective_date {
            xbom_model.effective_date = ActiveValue::Set(effective_date.clone());
        }
        if let ActiveValue::Set(status) = &xbom_data.status {
            xbom_model.status = ActiveValue::Set(status.clone());
        }

        let now = chrono::Utc::now().naive_utc();
        xbom_model.updated_at = ActiveValue::Set(now);

        let updated = xbom_model.update(db).await?;
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Deletes an XBOM from the database

# Args
* `db` - Database connection
* `id` - XBOM ID to delete

# Returns
* `Result<bool>` - True if XBOM was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_xbom(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = Xbom::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}

/**
The rolled-up material cost of a BOM subtree, plus how many unpriced lines
are missing from it.

`total` is qty-weighted through nested BOMs. `unpriced_count` counts distinct
unpriced lines *below* the BOM, not occurrences — a subassembly missing one
part shows 1 no matter how many copies the parent uses.

`direct_cost`/`direct_unpriced` describe the BOM's own rows only — the
Edit-BOM card's metric: Σ qty × unit_cost over priced direct lines, plus
the count of direct lines that carry no price at this level.
*/
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RolledUpCost {
    pub total: Decimal,
    pub unpriced_count: usize,
    pub direct_cost: Decimal,
    pub direct_unpriced: usize,
}

/**
Rolls up every BOM's subtree cost, keyed by xbom id.

Preloads items, asset costs and the asset→BOM map once, then walks each BOM
with a memoized DFS. Per line, in order:
* a priced component contributes `unit_cost × qty` — its price wins even if
  the asset also owns a BOM;
* an unpriced component with a BOM of its own recurses;
* anything else uncostable (NULL component, unpriced leaf) counts as one
  unpriced line.

`uq_xboms_asset_id` stops two BOMs per asset but not A→B→A across assets, so
the walk carries a path-local visited list and cuts a cycle at (0, 0) — the
BOM list endpoint would otherwise recurse forever on data the UI can create.

shortcut: cycle members silently cost 0 — surface an error if real MES data
ever needs circular BOMs rejected rather than neutralised.
*/
pub async fn rolled_up_costs(db: &DatabaseConnection) -> Result<HashMap<i32, RolledUpCost>, DbErr> {
    use crate::models::{assets::Entity as Asset, xbom_items::Entity as XbomItem, xbom_items::Model as XbomItemModel};

    fn walk(
        asset_id: i32,
        path: &mut Vec<i32>,
        unit_cost: &HashMap<i32, Decimal>,
        bom_of_asset: &HashMap<i32, i32>,
        items_of_bom: &HashMap<i32, Vec<XbomItemModel>>,
        memo: &mut HashMap<i32, RolledUpCost>,
    ) -> RolledUpCost {
        // A priced asset is a priced leaf: its unit_cost wins over any BOM.
        if let Some(cost) = unit_cost.get(&asset_id) {
            return RolledUpCost { total: *cost, unpriced_count: 0, direct_cost: Decimal::ZERO, direct_unpriced: 0 };
        }
        if let Some(hit) = memo.get(&asset_id) {
            return *hit;
        }
        let bom_id = match bom_of_asset.get(&asset_id) {
            Some(id) => *id,
            // Unpriced and no BOM to recurse into: an uncostable leaf.
            None => return RolledUpCost { total: Decimal::ZERO, unpriced_count: 1, direct_cost: Decimal::ZERO, direct_unpriced: 0 },
        };
        if path.contains(&asset_id) {
            return RolledUpCost { total: Decimal::ZERO, unpriced_count: 0, direct_cost: Decimal::ZERO, direct_unpriced: 0 };
        }
        path.push(asset_id);
        let mut total = Decimal::ZERO;
        let mut unpriced = 0;
        for item in items_of_bom.get(&bom_id).into_iter().flatten() {
            let qty = Decimal::from(item.quantity);
            match item.component_asset_id {
                // Legacy rule: a line with no component asset is uncostable.
                None => unpriced += 1,
                Some(component) => {
                    let child = walk(component, path, unit_cost, bom_of_asset, items_of_bom, memo);
                    total += child.total * qty;
                    // The child's missing parts count once per line, not per
                    // unit — "distinct unpriced parts below this line".
                    unpriced += child.unpriced_count;
                }
            }
        }
        path.pop();
        let result = RolledUpCost { total, unpriced_count: unpriced, direct_cost: Decimal::ZERO, direct_unpriced: 0 };
        memo.insert(asset_id, result);
        result
    }

    let items = XbomItem::find().all(db).await?;
    let assets = Asset::find().all(db).await?;
    let boms = Xbom::find().all(db).await?;

    let unit_cost: HashMap<i32, Decimal> = assets
        .iter()
        .filter_map(|a| a.unit_cost.map(|c| (a.id, c)))
        .collect();
    let bom_of_asset: HashMap<i32, i32> = boms
        .iter()
        .filter_map(|b| b.asset_id.map(|aid| (aid, b.id)))
        .collect();
    let mut items_of_bom: HashMap<i32, Vec<XbomItemModel>> = HashMap::new();
    for item in items {
        items_of_bom.entry(item.xbom_id).or_default().push(item);
    }

    let mut memo: HashMap<i32, RolledUpCost> = HashMap::new();
    let mut path: Vec<i32> = Vec::new();
    let mut out: HashMap<i32, RolledUpCost> = HashMap::new();
    for bom in &boms {
        // An unclaimed BOM has no subject asset to price against; callers omit
        // its cost keys rather than showing a misleading zero.
        let Some(asset_id) = bom.asset_id else { continue };
        let rolled = walk(asset_id, &mut path, &unit_cost, &bom_of_asset, &items_of_bom, &mut memo);
        // The card's metric: the BOM's own rows, no recursion.
        let mut direct_cost = Decimal::ZERO;
        let mut direct_unpriced = 0;
        for item in items_of_bom.get(&bom.id).into_iter().flatten() {
            match item.component_asset_id.and_then(|c| unit_cost.get(&c)) {
                Some(cost) => direct_cost += *cost * Decimal::from(item.quantity),
                None => direct_unpriced += 1,
            }
        }
        out.insert(bom.id, RolledUpCost {
            total: rolled.total,
            unpriced_count: rolled.unpriced_count,
            direct_cost,
            direct_unpriced,
        });
    }
    Ok(out)
}

/**
The value of every asset: a BOM-owning asset takes its BOM's rolled-up entry;
a purchased asset without a BOM takes its unit cost; an asset with neither has
no key — callers render "—".
*/
pub async fn asset_values(db: &DatabaseConnection) -> Result<HashMap<i32, RolledUpCost>, DbErr> {
    use crate::models::assets::Entity as Asset;

    let costs = rolled_up_costs(db).await?;
    let boms = Xbom::find().all(db).await?;
    let assets = Asset::find().all(db).await?;
    let bom_of_asset: HashMap<i32, i32> = boms
        .iter()
        .filter_map(|b| b.asset_id.map(|aid| (aid, b.id)))
        .collect();
    let mut out: HashMap<i32, RolledUpCost> = HashMap::new();
    for a in &assets {
        if let Some(bom_id) = bom_of_asset.get(&a.id) {
            if let Some(cost) = costs.get(bom_id) {
                out.insert(a.id, *cost);
            }
        } else if let Some(uc) = a.unit_cost {
            out.insert(a.id, RolledUpCost { total: uc, unpriced_count: 0, direct_cost: Decimal::ZERO, direct_unpriced: 0 });
        }
    }
    Ok(out)
}
