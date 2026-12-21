use crate::models::work_station_assets::{
    ActiveModel as StationAssetActiveModel, Column as StationAssetColumn, Entity as WorkStationAsset,
    Model as WorkStationAssetModel,
};
use crate::models::work_stations::{ActiveModel, Column, Entity as WorkStation, Model as WorkStationModel};
use sea_orm::*;
use sea_orm::FromQueryResult;
use std::collections::HashMap;

#[derive(FromQueryResult)]
struct ShapeRow {
    id: i32,
    /// `ST_AsGeoJSON` text of the footprint shape; NULL when unset.
    geo: Option<String>,
}

/// `id -> [[x,y],...]` footprint shapes in the wire shape — mirror of
/// `work_centers_service::shape_map` (SeaORM cannot map `geometry(Polygon, 0)`).
async fn shape_map(db: &DatabaseConnection) -> Result<HashMap<i32, serde_json::Value>, DbErr> {
    let stmt = Statement::from_string(
        DbBackend::Postgres,
        "SELECT id, ST_AsGeoJSON(shape) AS geo FROM work_stations",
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
Retrieves every work station from the database

# Args
* `db` - Database connection

# Returns
* `Result<Vec<WorkStationModel>>` - Vector of all work stations, with their
  footprint shapes merged from the geometry column, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_all_work_stations(db: &DatabaseConnection) -> Result<Vec<WorkStationModel>, DbErr> {
    let mut stations = WorkStation::find().order_by(Column::Id, Order::Asc).all(db).await?;
    let mut shapes = shape_map(db).await?;
    for s in stations.iter_mut() {
        s.shape = shapes.remove(&s.id).unwrap_or_else(|| serde_json::json!([]));
    }
    Ok(stations)
}

/**
Retrieves every work station in one work center, ordered by id

# Args
* `db` - Database connection
* `work_center_id` - Work center ID to filter by

# Returns
* `Result<Vec<WorkStationModel>>` - Vector of work stations in the center or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_work_stations_by_center(
    db: &DatabaseConnection,
    work_center_id: i32,
) -> Result<Vec<WorkStationModel>, DbErr> {
    let mut stations = WorkStation::find()
        .filter(Column::WorkCenterId.eq(work_center_id))
        .order_by(Column::Id, Order::Asc)
        .all(db)
        .await?;
    let mut shapes = shape_map(db).await?;
    for s in stations.iter_mut() {
        s.shape = shapes.remove(&s.id).unwrap_or_else(|| serde_json::json!([]));
    }
    Ok(stations)
}

/**
Retrieves a work station by ID from the database

# Args
* `db` - Database connection
* `id` - Work station ID to retrieve

# Returns
* `Result<Option<WorkStationModel>>` - Work station if found, None if not found, or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn get_work_station_by_id(db: &DatabaseConnection, id: i32) -> Result<Option<WorkStationModel>, DbErr> {
    let mut station = WorkStation::find_by_id(id).one(db).await?;
    if let Some(s) = station.as_mut() {
        s.shape = shape_map(db).await?.remove(&id).unwrap_or_else(|| serde_json::json!([]));
    }
    Ok(station)
}

/**
Finds the work station carrying `code`, if one exists.

Backs the 422 that stops two stations claiming one code: the column is UNIQUE
from m028, so a raw insert would surface a Postgres violation string.
*/
pub async fn find_work_station_by_code(db: &DatabaseConnection, code: &str) -> Result<Option<WorkStationModel>, DbErr> {
    WorkStation::find().filter(Column::Code.eq(code)).one(db).await
}

/**
Creates a work station in the database

# Args
* `db` - Database connection
* `data` - Data for creating a new work station

# Returns
* `Result<WorkStationModel>` - The created work station or database error

# Errors
* Returns DbErr if database query fails
*/
pub async fn create_work_station(db: &DatabaseConnection, data: &ActiveModel) -> Result<WorkStationModel, DbErr> {
    data.clone().insert(db).await
}

/**
Updates a work station in place.

Same contract as `update_cage`: the caller converts the stored row into an
`ActiveModel`, sets only what changed, and has confirmed the row exists first.
*/
pub async fn update_work_station(db: &DatabaseConnection, data: &ActiveModel) -> Result<WorkStationModel, DbErr> {
    data.clone().update(db).await
}

/**
Deletes a work station from the database. Its equipment assignments cascade
(`fk_work_station_assets_work_station_id`).
*/
pub async fn delete_work_station(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = WorkStation::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}

// ── Placement (PostGIS, rounds 4 & 4.5) ─────────────────────────────────────
// Floor and station footprints are `geometry(Polygon, 0)` — round 4.5 made
// stations polygons (a station may be U-shaped, not just rectangular); all
// fit/free-spot math runs in SQL. ST_Covers (not ST_Contains) so stations may
// sit flush against a wall. Overlap is the DE-9IM pattern '2********' —
// interiors intersect in area — so stations may touch edge-to-edge but never
// overlap. GeoJSON literals are built from parsed integers only, so SQL is
// assembled with `format!` (house raw-SQL pattern; no injection surface).
// ST_GeomFromGeoJSON assumes WGS84, so every literal is wrapped
// ST_SetSRID(..., 0) — a bare insert silently stores SRID 4326 and then breaks
// the SRID-0 envelope math with mixed-SRID errors.

#[derive(FromQueryResult)]
struct ShapeFitsRow {
    fits: bool,
}

#[derive(FromQueryResult)]
struct FreeSpotRow {
    gx: i32,
    gy: i32,
}

/**
Whether the footprint ring `points` (wire shape `[[x,y],…]`) fits entirely
inside work center `center_id`'s floor shape without overlapping another
station.

`exclude_station_id` lets an update re-check a station against itself. Fewer
than 3 points parses to nothing and fits nothing; a center with no floor shape
(NULL) also fits nothing.
*/
pub async fn shape_fits(
    db: &DatabaseConnection,
    center_id: i32,
    points: &serde_json::Value,
    exclude_station_id: Option<i32>,
) -> Result<bool, DbErr> {
    let ring: Vec<[i32; 2]> = serde_json::from_value(points.clone()).unwrap_or_default();
    if ring.len() < 3 {
        return Ok(false);
    }
    let exclude = match exclude_station_id {
        Some(id) => format!("ws.id <> {id}"),
        None => "true".to_string(),
    };
    let geo = crate::geometry::polygon_geojson(&ring);
    let sql = format!(
        r#"SELECT ST_Covers(wc.shape, ST_SetSRID(ST_GeomFromGeoJSON('{geo}'), 0)) AS fits
           FROM work_centers wc
           WHERE wc.id = {center_id}
             AND wc.shape IS NOT NULL
             AND NOT EXISTS (
               SELECT 1 FROM work_stations ws
               WHERE ws.work_center_id = wc.id
                 AND ({exclude})
                 AND ST_Relate(ST_SetSRID(ST_GeomFromGeoJSON('{geo}'), 0), ws.shape, '2********')
             )"#
    );
    let stmt = Statement::from_string(DbBackend::Postgres, sql);
    let rows: Vec<ShapeFitsRow> = ShapeFitsRow::find_by_statement(stmt).all(db).await?;
    Ok(rows.first().map(|r| r.fits).unwrap_or(false))
}

/**
The first free grid spot for a `width`×`height` station in work center
`center_id`, or None when nothing fits (or the center has no floor shape).

Scans the floor shape's bounding box on a 40px grid, row-major (top-to-bottom,
left-to-right — the same order the frontend used before placement moved into
the database), keeping only spots fully covered by the floor and clear of
every station already in the center.
*/
pub async fn find_free_spot(
    db: &DatabaseConnection,
    center_id: i32,
    width: i32,
    height: i32,
) -> Result<Option<(i32, i32)>, DbErr> {
    let sql = format!(
        r#"SELECT gx, gy
           FROM (SELECT shape FROM work_centers WHERE id = {center_id} AND shape IS NOT NULL) wc
           CROSS JOIN LATERAL generate_series(
               ST_XMin(wc.shape)::int, ST_XMax(wc.shape)::int - {width}, 40) AS gx
           CROSS JOIN LATERAL generate_series(
               ST_YMin(wc.shape)::int, ST_YMax(wc.shape)::int - {height}, 40) AS gy
           WHERE ST_Covers(wc.shape, ST_MakeEnvelope(gx, gy, gx + {width}, gy + {height}, 0))
             AND NOT EXISTS (
               SELECT 1 FROM work_stations ws
               WHERE ws.work_center_id = {center_id}
                 AND ST_Relate(
                       ST_MakeEnvelope(gx, gy, gx + {width}, gy + {height}, 0),
                       ws.shape, '2********')
             )
           ORDER BY gy, gx
           LIMIT 1"#
    );
    let stmt = Statement::from_string(DbBackend::Postgres, sql);
    let rows: Vec<FreeSpotRow> = FreeSpotRow::find_by_statement(stmt).all(db).await?;
    Ok(rows.first().map(|r| (r.gx, r.gy)))
}

/**
The first wall-flush spot for a `width`×`height` box in work center `center_id`,
or None when nothing fits (or the center has no floor shape).

Default-at-create placement for tool cabinets (spec 2026-12-20 round 3c): the
backend port of the frontend's `findWallSpot` (deleted from
`workCenterLayout.ts` in the same change). Scans the floor's horizontal edges
top-down and walks each edge in `EDGE_STEP` steps, keeping spots whose corners
sit `CONTAIN_EPS` inside the floor and that clear every station already in the
center by `WALL_GAP`. Coordinates stay absolute canvas px — the scan is
translation-invariant, so the frontend's node-local normalization was surplus.

shortcut: corner-only containment is exact for the orthogonal seeded floors —
upgrade to edge sampling if curved/concave floors appear.
*/
pub async fn find_wall_spot(db: &DatabaseConnection, center_id: i32, width: i32, height: i32) -> Result<Option<(i32, i32)>, DbErr> {
    let rings = |rows: Vec<ShapeRow>| -> Vec<Vec<[i32; 2]>> {
        rows.into_iter()
            .filter_map(|r| r.geo)
            .map(|g| crate::geometry::points_from_geojson(&serde_json::from_str(&g).unwrap_or_default()))
            .collect()
    };
    let floor_stmt = Statement::from_string(
        DbBackend::Postgres,
        format!("SELECT id, ST_AsGeoJSON(shape) AS geo FROM work_centers WHERE id = {center_id} AND shape IS NOT NULL"),
    );
    let floors: Vec<ShapeRow> = ShapeRow::find_by_statement(floor_stmt).all(db).await?;
    let floor = rings(floors).into_iter().next().unwrap_or_default();
    let obstacle_stmt = Statement::from_string(
        DbBackend::Postgres,
        format!(
            "SELECT id, ST_AsGeoJSON(shape) AS geo FROM work_stations WHERE work_center_id = {center_id} AND shape IS NOT NULL"
        ),
    );
    let obstacle_rows: Vec<ShapeRow> = ShapeRow::find_by_statement(obstacle_stmt).all(db).await?;
    Ok(wall_spot_in(&floor, &rings(obstacle_rows), width, height))
}

/**
Pure wall-flush placement geometry behind `find_wall_spot` (behavioral port of
the frontend's `findWallSpot`): the first `(x, y)` where a `width`×`height` box
hangs inside `ring` without touching any obstacle rings. Horizontal edges are
scanned top-down; each edge is walked in `EDGE_STEP` steps from its left end,
and the box's far edge is tried last so an edge narrower than one step still
gets checked.
*/
fn wall_spot_in(ring: &[[i32; 2]], obstacles: &[Vec<[i32; 2]>], width: i32, height: i32) -> Option<(i32, i32)> {
    if ring.len() < 3 {
        return None;
    }
    const WALL_GAP: i32 = 4;
    const EDGE_STEP: i32 = 10;
    const CONTAIN_EPS: i32 = 2;

    // Ray casting in f64, mirroring the JS original's float division.
    let point_in_polygon = |px: i32, py: i32| -> bool {
        let mut inside = false;
        let n = ring.len();
        for i in 0..n {
            let [xi, yi] = ring[i];
            let [xj, yj] = ring[(i + n - 1) % n];
            let (px, py) = (px as f64, py as f64);
            if (yi as f64 > py) != (yj as f64 > py) && px < ((xj as f64 - xi as f64) * (py - yi as f64)) / (yj as f64 - yi as f64) + xi as f64 {
                inside = !inside;
            }
        }
        inside
    };

    // Obstacle bounding boxes; rings too short to bound a box are skipped.
    let boxes: Vec<(i32, i32, i32, i32)> = obstacles
        .iter()
        .filter(|r| r.len() >= 2)
        .map(|r| {
            let xs: Vec<i32> = r.iter().map(|p| p[0]).collect();
            let ys: Vec<i32> = r.iter().map(|p| p[1]).collect();
            let (min_x, max_x) = (xs.iter().min().copied().unwrap_or(0), xs.iter().max().copied().unwrap_or(0));
            let (min_y, max_y) = (ys.iter().min().copied().unwrap_or(0), ys.iter().max().copied().unwrap_or(0));
            (min_x, min_y, max_x - min_x, max_y - min_y)
        })
        .collect();

    let fits = |x: i32, y: i32| -> bool {
        let inside = point_in_polygon(x + CONTAIN_EPS, y + CONTAIN_EPS)
            && point_in_polygon(x + width - CONTAIN_EPS, y + CONTAIN_EPS)
            && point_in_polygon(x + CONTAIN_EPS, y + height - CONTAIN_EPS)
            && point_in_polygon(x + width - CONTAIN_EPS, y + height - CONTAIN_EPS);
        inside
            && !boxes
                .iter()
                .any(|&(ox, oy, ow, oh)| {
                    x - WALL_GAP < ox + ow && x + width + WALL_GAP > ox && y - WALL_GAP < oy + oh && y + height + WALL_GAP > oy
                })
    };

    let mut edges: Vec<(i32, i32, i32)> = Vec::new();
    let n = ring.len();
    for i in 0..n {
        let [ax, ay] = ring[i];
        let [bx, by] = ring[(i + 1) % n];
        if (ay - by).abs() < 1 {
            edges.push((ay, std::cmp::min(ax, bx), std::cmp::max(ax, bx)));
        }
    }
    edges.sort_by_key(|e| e.0);

    for (edge_y, min_x, max_x) in edges {
        let last_x = max_x - width;
        for y in [edge_y, edge_y - height] {
            let mut x = min_x;
            while x <= last_x {
                if fits(x, y) {
                    return Some((x, y));
                }
                x += EDGE_STEP;
            }
            if last_x > min_x && fits(last_x, y) {
                return Some((last_x, y));
            }
        }
    }
    None
}

#[cfg(test)]
mod placement_tests {
    use super::*;

    /// A rectangular floor in the seeded centers' shape family.
    fn floor() -> Vec<[i32; 2]> {
        vec![[0, 0], [400, 0], [400, 300], [0, 300]]
    }

    #[test]
    fn wall_spot_lands_flush_under_the_top_wall() {
        let spot = wall_spot_in(&floor(), &[], 160, 44).expect("a spot on an empty floor");
        assert_eq!(spot, (0, 0), "the scan starts at the top-left corner");
    }

    #[test]
    fn wall_spot_steps_along_the_wall_past_an_obstacle() {
        let obstacle = vec![[0, 0], [100, 0], [100, 80], [0, 80]];
        let spot = wall_spot_in(&floor(), &[obstacle], 160, 44).expect("a spot right of the station");
        assert_eq!(spot.1, 0, "still flush with the top wall");
        assert!(spot.0 >= 100, "clear of the station's bounding box");
    }

    #[test]
    fn wall_spot_none_on_a_too_small_or_missing_floor() {
        assert_eq!(wall_spot_in(&[], &[], 160, 44), None, "a missing floor fits nothing");
        let tiny = vec![[0, 0], [50, 0], [50, 20], [0, 20]];
        assert_eq!(wall_spot_in(&tiny, &[], 160, 44), None, "a 50×20 floor cannot hold a 160×44 closet");
    }
}

/**
Stores a station's footprint shape (`shape` geometry column).

`points` is the wire shape `[[x,y],…]` in absolute canvas px (validated by the
API); fewer than 3 points clears the shape to NULL. Re-serialized through
`crate::geometry::polygon_geojson` (which closes the ring, as
`ST_GeomFromGeoJSON` requires) so the stored geometry round-trips exactly.
*/
pub async fn set_work_station_shape(
    db: &DatabaseConnection,
    id: i32,
    points: &serde_json::Value,
) -> Result<(), DbErr> {
    let ring: Vec<[i32; 2]> = serde_json::from_value(points.clone()).unwrap_or_default();
    if ring.len() < 3 {
        // NULL = unset; `ST_GeomFromGeoJSON` would reject a short ring.
        db.execute_unprepared(&format!("UPDATE work_stations SET shape = NULL WHERE id = {id}"))
            .await?;
        return Ok(());
    }
    let geo = crate::geometry::polygon_geojson(&ring);
    db.execute_unprepared(&format!(
        "UPDATE work_stations SET shape = ST_SetSRID(ST_GeomFromGeoJSON('{geo}'), 0) WHERE id = {id}"
    ))
    .await?;
    Ok(())
}

// ── Equipment assignment (work_station_assets) ──────────────────────────────

/**
Retrieves every equipment assignment, ordered by id.
*/
pub async fn get_all_station_assets(db: &DatabaseConnection) -> Result<Vec<WorkStationAssetModel>, DbErr> {
    WorkStationAsset::find()
        .order_by(StationAssetColumn::Id, Order::Asc)
        .all(db)
        .await
}

/**
Finds the assignment of `asset_id` to `work_station_id`, if one exists.

Backs the 422 that stops the same equipment sitting at one station twice
(UNIQUE (work_station_id, asset_id) from m028).
*/
pub async fn find_station_asset(
    db: &DatabaseConnection,
    work_station_id: i32,
    asset_id: i32,
) -> Result<Option<WorkStationAssetModel>, DbErr> {
    WorkStationAsset::find()
        .filter(StationAssetColumn::WorkStationId.eq(work_station_id))
        .filter(StationAssetColumn::AssetId.eq(asset_id))
        .one(db)
        .await
}

/**
Assigns equipment (an asset) to a work station.
*/
pub async fn assign_asset_to_station(
    db: &DatabaseConnection,
    data: &StationAssetActiveModel,
) -> Result<WorkStationAssetModel, DbErr> {
    data.clone().insert(db).await
}

/**
Removes one equipment assignment (unassign).
*/
pub async fn unassign_asset_from_station(db: &DatabaseConnection, id: i32) -> Result<bool, DbErr> {
    let result = WorkStationAsset::delete_by_id(id).exec(db).await?;
    Ok(result.rows_affected > 0)
}

/**
Fetches one assignment row by id.

The unassign route needs the asset before the delete so consumed equipment can
be handed back to inventory.
*/
pub async fn get_station_asset_by_id(
    db: &DatabaseConnection,
    id: i32,
) -> Result<Option<WorkStationAssetModel>, DbErr> {
    WorkStationAsset::find_by_id(id).one(db).await
}

/**
Hands one unit of stock back for every equipment asset installed at a station —
the set-based mirror of d030 `down()`'s restore. The delete handler must call
this BEFORE deleting the station: the assignment rows cascade away with it, and
after the cascade the consumed units are stranded.
*/
pub async fn return_equipment_to_stock(db: &DatabaseConnection, station_id: i32) -> Result<(), DbErr> {
    db.execute_unprepared(&format!(
        r#"UPDATE inventory i
           SET quantity = i.quantity + 1
           FROM work_station_assets wsa
           JOIN assets a ON a.id = wsa.asset_id
           WHERE a.is_equipment = TRUE AND i.asset_id = a.id
             AND wsa.work_station_id = {station_id}"#
    ))
    .await?;
    Ok(())
}