use crate::models::work_centers::{ActiveModel, Entity as WorkCenter, Model as WorkCenterModel, Column};
use sea_orm::*;
use sea_orm::FromQueryResult;
use std::collections::HashMap;

#[derive(FromQueryResult)]
struct ShapeRow {
    id: i32,
    /// `ST_AsGeoJSON` text of the floor shape; NULL when the floor is unset.
    geo: Option<String>,
}

/// `id -> [[x,y],...]` floor shapes in the wire shape. SeaORM cannot map
/// `geometry(Polygon, 0)`, so shapes ride in through raw SQL and are merged
/// onto the Models by the callers below (round 4; column renamed `polygon` →
/// `shape` in round 4.5).
async fn shape_map(db: &DatabaseConnection) -> Result<HashMap<i32, serde_json::Value>, DbErr> {
    let stmt = Statement::from_string(
        DbBackend::Postgres,
        "SELECT id, ST_AsGeoJSON(shape) AS geo FROM work_centers",
    );
    let rows: Vec<ShapeRow> = ShapeRow::find_by_statement(stmt).all(db).await?;
    let mut map = HashMap::new();
    for r in rows {
        let points = r
            .geo
            .as_deref()
            .map(|g| crate::geometry::points_from_geojson(&serde_json::from_str(g).unwrap_or_default()))
            .unwrap_or_default();
        let ring: Vec<serde_json::Value> = points
            .into_iter()
            .map(|[x, y]| serde_json::json!([x, y]))
            .collect();
        map.insert(r.id, serde_json::Value::Array(ring));
    }
    Ok(map)
}

/**
Retrieves all work centers from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<WorkCenterModel>>` - Vector of all work centers, with the floor
  shape merged from the geometry column, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_work_centers(db: &DatabaseConnection) -> Result<Vec<WorkCenterModel>, DbErr> {
    let mut centers = WorkCenter::find()
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await?;
    let mut shapes = shape_map(db).await?;
    for c in centers.iter_mut() {
        c.shape = shapes.remove(&c.id).unwrap_or_else(|| serde_json::json!([]));
    }
    Ok(centers)
}

/**
Retrieves a work center by ID from the database

# Args
* `db` - Database connection
* `id` - Work center ID to retrieve

# Returns
* `Result<Option<WorkCenterModel>>` - Work center (shape merged) if found,
  None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_work_center_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<WorkCenterModel>, DbErr> {
    let mut center = WorkCenter::find_by_id(id).one(db).await?;
    if let Some(c) = center.as_mut() {
        c.shape = shape_map(db).await?.remove(&id).unwrap_or_else(|| serde_json::json!([]));
    }
    Ok(center)
}

/**
Creates a new work center in the database

The floor shape is a geometry column and not part of `ActiveModel` — set it
after the insert with [`set_work_center_shape`].

# Args
* `db` - Database connection
* `work_center_data` - Data for creating a new work center

# Returns
* `Result<WorkCenterModel>` - The created work center or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_work_center(db: &DatabaseConnection, work_center_data: &ActiveModel) -> Result<WorkCenterModel, DbErr> {
    work_center_data.clone().insert(db).await
}

/**
Updates an existing work center in the database

`shape` is not an `ActiveModel` field (geometry column): the API layer writes
it through [`set_work_center_shape`] before calling this, and the shape is
merged back into the returned row here so every caller sees the stored ring.

# Args
* `db` - Database connection
* `id` - Work center ID to update
* `work_center_data` - Data for updating the work center

# Returns
* `Result<Option<WorkCenterModel>>` - Updated work center (shape merged) if
  found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn update_work_center(db: &DatabaseConnection, id: i32, work_center_data: &ActiveModel) -> Result<Option<WorkCenterModel>, DbErr> {
    let work_center = WorkCenter::find_by_id(id).one(db).await?;

    if let Some(work_center) = work_center {
        // Update the existing work center
        let mut work_center_model: ActiveModel = work_center.into();

        // Copy values from work_center_data to work_center_model
        if let ActiveValue::Set(code) = &work_center_data.code {
            work_center_model.code = ActiveValue::Set(code.clone());
        }
        if let ActiveValue::Set(name) = &work_center_data.name {
            work_center_model.name = ActiveValue::Set(name.clone());
        }
        if let ActiveValue::Set(description) = &work_center_data.description {
            work_center_model.description = ActiveValue::Set(description.clone());
        }
        if let ActiveValue::Set(location) = &work_center_data.location {
            work_center_model.location = ActiveValue::Set(location.clone());
        }
        if let ActiveValue::Set(capacity) = &work_center_data.capacity {
            work_center_model.capacity = ActiveValue::Set(capacity.clone());
        }
        if let ActiveValue::Set(is_active) = &work_center_data.is_active {
            work_center_model.is_active = ActiveValue::Set(is_active.clone());
        }
        let now = chrono::Utc::now().naive_utc();
        work_center_model.updated_at = ActiveValue::Set(now);

        let mut updated = work_center_model.update(db).await?;
        updated.shape = shape_map(db).await?.remove(&id).unwrap_or_else(|| serde_json::json!([]));
        Ok(Some(updated))
    } else {
        Ok(None)
    }
}

/**
Stores a work center's floor shape (`shape` geometry column).

`points` is the wire shape `[[x,y],...]` (integer px, validated by the API); an
empty ring clears the outline to NULL = unset. The ring is re-serialized through
`crate::geometry::polygon_geojson` — which closes it, as `ST_GeomFromGeoJSON`
requires — so the stored geometry round-trips exactly. Coordinates that are not
integers fail the parse and clear the shape rather than storing garbage.
*/
pub async fn set_work_center_shape(
    db: &DatabaseConnection,
    id: i32,
    points: &serde_json::Value,
) -> Result<(), DbErr> {
    let ring: Vec<[i32; 2]> = serde_json::from_value(points.clone()).unwrap_or_default();
    if ring.is_empty() {
        // NULL = unset floor; `ST_GeomFromGeoJSON` would reject an empty ring.
        db.execute_unprepared(&format!(
            "UPDATE work_centers SET shape = NULL WHERE id = {id}"
        ))
        .await?;
        return Ok(());
    }
    // The GeoJSON is built from parsed integers only (no quotes, no injection
    // surface) — inlining matches the house raw-SQL pattern (`exec_raw_sql`).
    let geo = crate::geometry::polygon_geojson(&ring);
    // ST_SetSRID(..., 0): ST_GeomFromGeoJSON assumes WGS84 — the column is SRID 0.
    db.execute_unprepared(&format!(
        "UPDATE work_centers SET shape = ST_SetSRID(ST_GeomFromGeoJSON('{geo}'), 0) WHERE id = {id}"
    ))
    .await?;
    Ok(())
}

/**
Deletes a work center from the database

# Args
* `db` - Database connection
* `id` - Work center ID to delete

# Returns
* `Result<bool>` - True if work center was deleted, false if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn delete_work_center(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = WorkCenter::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}