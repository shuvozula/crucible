//! Route-level tests for the work-station catalog API.
//!
//! Same reasoning as `cages_api_test.rs`: service tests call the service layer
//! directly and cannot see a route-shadowing 405, so these drive the real
//! actix router and prove every method reachable — with the camelCase GET wire
//! shape and the 422/404 envelopes exercised end to end.

use crate::common::{test_db, TestDb};
use rstest::*;

#[cfg(test)]
mod work_stations_api_tests {
    use super::*;
    use actix_web::{test, web, App};
    use crucible_backend::models::work_station_assets;
    use crucible_backend::services::{assets_service, inventory_service, work_centers_service};
    use sea_orm::*;

    /// Every method resolves; duplicate codes, blank fields, unknown ids and
    /// bad equipment payloads answer readably (422/404) instead of a 500
    /// carrying a driver error string.
    #[rstest]
    #[tokio::test]
    async fn test_work_station_routes_resolve_and_validate(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Stations hang off a work center and equipment points at an asset;
        // the seed plants five centers and 31 equipment assets, so both exist.
        let center_id = work_centers_service::get_all_work_centers(db)
            .await
            .expect("fetch work centers")
            .first()
            .expect("a seeded work center")
            .id;
        let asset_id = assets_service::get_all_assets(db)
            .await
            .expect("fetch assets")
            .first()
            .expect("a seeded asset")
            .id;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::work_stations::config),
        )
        .await;

        let post = |body: serde_json::Value| {
            let req = test::TestRequest::post().uri("/api/work-stations").set_json(body).to_request();
            test::call_service(&app, req)
        };

        // ── POST 201 ──────────────────────────────────────────────────────
        // No shape in the payload → PostGIS picks the first free 160×100 spot
        // (round 4/4.5); the response carries the stored ring.
        let resp = post(serde_json::json!({
            "workCenterId": center_id, "code": "WS-API-01", "name": "Routed Station",
            "kind": "bench",
        }))
        .await;
        assert_eq!(resp.status(), 201, "POST /api/work-stations must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let id = body["data"]["id"].as_i64().expect("POST should return the new station");
        assert_eq!(body["data"]["code"], "WS-API-01");
        let shape = body["data"]["shape"].as_array().cloned().expect("auto-placed shape");
        assert!(shape.len() >= 3, "a station shape is a ring of >= 3 points, got {shape:?}");

        // ── POST validation, each a 422 and not a 500 ─────────────────────
        let cases: Vec<(serde_json::Value, &str)> = vec![
            (serde_json::json!({ "workCenterId": center_id, "name": "No Code" }), "code is required"),
            (serde_json::json!({ "workCenterId": center_id, "code": "WS-API-02" }), "name is required"),
            (serde_json::json!({ "code": "WS-API-03", "name": "No Center" }), "workCenterId is required"),
            (serde_json::json!({ "workCenterId": center_id, "code": "   ", "name": "Blank Code" }), "a blank code is absent, not a station"),
            (serde_json::json!({ "workCenterId": center_id, "code": "WS-API-01", "name": "Duplicate" }), "duplicate code"),
            (serde_json::json!({ "workCenterId": center_id, "code": "WS-API-04", "name": "Bad Shape", "shape": "east" }), "a non-array shape"),
            (serde_json::json!({ "workCenterId": center_id, "code": "WS-API-05", "name": "Short Ring", "shape": [[0, 0], [1, 1]] }), "a two-point ring"),
        ];
        for (payload, why) in cases {
            let resp = post(payload).await;
            assert_eq!(resp.status(), 422, "{why} must be a 422");
            let body: serde_json::Value = test::read_body_json(resp).await;
            assert!(
                body["message"].as_str().unwrap_or_default().len() > 10,
                "{why} must carry a readable message, got {body}"
            );
        }

        // ── GET list -> 200, camelCase wire shape ─────────────────────────
        let req = test::TestRequest::get().uri("/api/work-stations").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "GET /api/work-stations must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let station = body["data"]
            .as_array()
            .expect("data should be an array")
            .iter()
            .find(|r| r["id"].as_i64() == Some(id))
            .expect("the new station should be in the list");
        assert_eq!(station["workCenterId"], center_id);
        assert_eq!(station["kind"], "bench");
        // The stored ring round-trips through PostGIS: GET's shape_map strips
        // the closing point ST_GeomFromGeoJSON required, so the wire shape is
        // exactly what POST returned.
        assert_eq!(station["shape"], serde_json::json!(shape), "shape must round-trip through PostGIS");
        assert!(station["equipment"].is_array(), "every station carries its equipment list");

        // The `?work_center_id=` filter narrows to one center; a non-integer
        // is a readable 422.
        let req = test::TestRequest::get()
            .uri(&format!("/api/work-stations?work_center_id={center_id}"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(
            body["data"]
                .as_array()
                .expect("array")
                .iter()
                .all(|r| r["workCenterId"] == center_id),
            "the filter must return only the center's stations"
        );
        let req = test::TestRequest::get().uri("/api/work-stations?work_center_id=abc").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "a non-integer work_center_id must be a 422");

        // ── GET by id -> 200, unknown -> 404 ──────────────────────────────
        let req = test::TestRequest::get().uri(&format!("/api/work-stations/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "GET /api/work-stations/{{id}} must be reachable");

        let req = test::TestRequest::get().uri("/api/work-stations/999999").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404, "an unknown station id must be a 404");

        // ── Equipment assignment round-trip ────────────────────────────────
        // POST /api/work-stations/{id}/assets -> 201; the station's equipment
        // list gains the asset with its row id (needed to unassign); duplicates
        // and unknown ids answer readably.
        let assign = |station: i64, body: serde_json::Value| {
            let req = test::TestRequest::post()
                .uri(&format!("/api/work-stations/{station}/assets"))
                .set_json(body)
                .to_request();
            test::call_service(&app, req)
        };
        let resp = assign(id, serde_json::json!({ "assetId": asset_id, "posX": 10, "posY": 20 })).await;
        assert_eq!(resp.status(), 201, "POST /api/work-stations/{{id}}/assets must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let assignment_id = body["data"]["id"].as_i64().expect("POST should return the assignment");

        let resp = assign(id, serde_json::json!({ "assetId": asset_id })).await;
        assert_eq!(resp.status(), 422, "a duplicate (station, asset) pair must be a 422");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["message"].as_str().unwrap_or_default().contains("already assigned"));

        let resp = assign(999999, serde_json::json!({ "assetId": asset_id })).await;
        assert_eq!(resp.status(), 422, "an unknown station must be a 422");
        let resp = assign(id, serde_json::json!({ "assetId": 999999 })).await;
        assert_eq!(resp.status(), 422, "an unknown asset must be a 422");
        let resp = assign(id, serde_json::json!({ "posX": 10 })).await;
        assert_eq!(resp.status(), 422, "a missing assetId must be a 422");

        // The GET wire shape nests the equipment entry with code/name.
        let req = test::TestRequest::get().uri(&format!("/api/work-stations/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        let body: serde_json::Value = test::read_body_json(resp).await;
        let equipment = body["data"]["equipment"].as_array().expect("equipment array");
        assert_eq!(equipment.len(), 1);
        assert_eq!(equipment[0]["id"], assignment_id);
        assert_eq!(equipment[0]["assetId"], asset_id);
        assert!(!equipment[0]["assetCode"].as_str().unwrap_or_default().is_empty());

        // ── Unassign -> 200, then 404 ─────────────────────────────────────
        let req = test::TestRequest::delete().uri(&format!("/api/work-station-assets/{assignment_id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "DELETE /api/work-station-assets/{{id}} must be reachable");

        let req = test::TestRequest::delete().uri(&format!("/api/work-station-assets/{assignment_id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404, "unassigning twice must be a 404");

        // ── PUT -> 200, merge semantics ───────────────────────────────────
        let req = test::TestRequest::put()
            .uri(&format!("/api/work-stations/{id}"))
            .set_json(serde_json::json!({ "name": "Renamed Station" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "PUT /api/work-stations/{{id}} must be reachable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["name"], "Renamed Station");
        assert_eq!(body["data"]["code"], "WS-API-01", "an absent code keeps its stored value");

        // A code another station holds is a 422; keeping its own is not. The
        // dup-code check is global, so the second station only has to exist
        // somewhere — placing it in another center keeps the first center's
        // auto-placement from running out of room.
        let second_center_id = work_centers_service::get_all_work_centers(db)
            .await
            .expect("fetch work centers")
            .get(1)
            .expect("a second seeded work center")
            .id;
        let resp = post(serde_json::json!({ "workCenterId": second_center_id, "code": "WS-API-02", "name": "Second Station" })).await;
        assert_eq!(resp.status(), 201, "the second station auto-places in another center");
        let _: serde_json::Value = test::read_body_json(resp).await;

        let req = test::TestRequest::put()
            .uri(&format!("/api/work-stations/{id}"))
            .set_json(serde_json::json!({ "code": "WS-API-02" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "a code another station holds must be a 422");

        let req = test::TestRequest::put()
            .uri("/api/work-stations/999999")
            .set_json(serde_json::json!({ "name": "Ghost" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404, "PUT on an unknown station must be a 404");

        // ── DELETE -> 200, then 404s ──────────────────────────────────────
        let req = test::TestRequest::delete().uri(&format!("/api/work-stations/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "DELETE /api/work-stations/{{id}} must be reachable");

        let req = test::TestRequest::get().uri(&format!("/api/work-stations/{id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404);

        let req = test::TestRequest::delete().uri("/api/work-stations/999999").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404, "DELETE on an unknown station must be a 404");
    }

    /// Consumed stock (note 2026-12-18): assigning equipment drops the aggregate
    /// inventory quantity by one; a consumed unit cannot be assigned again until
    /// it is unassigned; unassigning hands it back.
    #[rstest]
    #[tokio::test]
    async fn test_assign_consumes_inventory(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // The seed installs every equipment unit — free one through the route
        // first, which is also what hands the stock back.
        let asset = assets_service::get_all_assets(db)
            .await
            .expect("fetch assets")
            .into_iter()
            .find(|a| a.is_equipment)
            .expect("a seeded equipment asset");
        let installed = work_station_assets::Entity::find()
            .filter(work_station_assets::Column::AssetId.eq(asset.id))
            .one(db)
            .await
            .expect("query assignment")
            .expect("the seed installs every equipment unit");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::work_stations::config),
        )
        .await;
        let req = test::TestRequest::delete()
            .uri(&format!("/api/work-station-assets/{}", installed.id))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "freeing the seeded unit must work");
        let stock = inventory_service::find_inventory_for_asset(db, asset.id)
            .await
            .expect("fetch inventory")
            .expect("equipment has a stock row");
        assert_eq!(stock.quantity, 1, "unassigning hands the unit back to stock");

        // Each station auto-places its first free spot; putting them in
        // different centers guarantees room without coupling to the floors.
        let center_ids: Vec<i32> = work_centers_service::get_all_work_centers(db)
            .await
            .expect("fetch work centers")
            .iter()
            .map(|c| c.id)
            .collect();
        assert!(center_ids.len() >= 2, "the seed plants at least two centers");
        let create_station = |center: i32, code: &str| {
            let req = test::TestRequest::post()
                .uri("/api/work-stations")
                .set_json(serde_json::json!({
                    "workCenterId": center, "code": code, "name": format!("{code} consume test"),
                    "kind": "bench",
                }))
                .to_request();
            test::call_service(&app, req)
        };
        let resp = create_station(center_ids[0], "WS-CONSUME-01").await;
        assert_eq!(resp.status(), 201);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let s1 = body["data"]["id"].as_i64().expect("station 1");
        let resp = create_station(center_ids[1], "WS-CONSUME-02").await;
        assert_eq!(resp.status(), 201);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let s2 = body["data"]["id"].as_i64().expect("station 2");

        let assign = |station: i64| {
            let req = test::TestRequest::post()
                .uri(&format!("/api/work-stations/{station}/assets"))
                .set_json(serde_json::json!({ "assetId": asset.id }))
                .to_request();
            test::call_service(&app, req)
        };

        // On-hand unit assigns; the stock is consumed to 0.
        let resp = assign(s1).await;
        assert_eq!(resp.status(), 201, "equipment on hand assigns");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let assignment_id = body["data"]["id"].as_i64().expect("assignment id");
        let stock = inventory_service::find_inventory_for_asset(db, asset.id)
            .await
            .expect("fetch inventory")
            .expect("stock row");
        assert_eq!(stock.quantity, 0, "assigning consumes the unit from stock");

        // The consumed unit cannot be taken by another station.
        let resp = assign(s2).await;
        assert_eq!(resp.status(), 422, "consumed equipment must not be assignable");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["message"].as_str().unwrap_or_default().contains("no inventory on hand"));

        // Unassigning hands it back.
        let req = test::TestRequest::delete()
            .uri(&format!("/api/work-station-assets/{assignment_id}"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        let stock = inventory_service::find_inventory_for_asset(db, asset.id)
            .await
            .expect("fetch inventory")
            .expect("stock row");
        assert_eq!(stock.quantity, 1, "unassigning restores the unit to stock");
    }

    /// Deleting a station hands its consumed equipment back to stock — the
    /// assignment rows cascade away with the station, so the restore must run
    /// first (bug fix 2026-12-18: deletes stranded the consumed units).
    #[rstest]
    #[tokio::test]
    async fn test_delete_station_returns_equipment_to_stock(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // The seed installs every equipment unit; free one through the route
        // to get a unit on hand (same setup as the consume test above).
        let asset = assets_service::get_all_assets(db)
            .await
            .expect("fetch assets")
            .into_iter()
            .find(|a| a.is_equipment)
            .expect("a seeded equipment asset");
        let installed = work_station_assets::Entity::find()
            .filter(work_station_assets::Column::AssetId.eq(asset.id))
            .one(db)
            .await
            .expect("query assignment")
            .expect("the seed installs every equipment unit");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::work_stations::config),
        )
        .await;
        let req = test::TestRequest::delete()
            .uri(&format!("/api/work-station-assets/{}", installed.id))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "freeing the seeded unit must work");
        let stock = inventory_service::find_inventory_for_asset(db, asset.id)
            .await
            .expect("fetch inventory")
            .expect("stock row");
        assert_eq!(stock.quantity, 1, "the unit is on hand before assignment");

        let center_id = work_centers_service::get_all_work_centers(db)
            .await
            .expect("fetch work centers")
            .first()
            .expect("a seeded work center")
            .id;
        let req = test::TestRequest::post()
            .uri("/api/work-stations")
            .set_json(serde_json::json!({
                "workCenterId": center_id, "code": "WS-DELETE-01",
                "name": "Delete returns stock", "kind": "bench",
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 201);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let station_id = body["data"]["id"].as_i64().expect("station id");

        let req = test::TestRequest::post()
            .uri(&format!("/api/work-stations/{station_id}/assets"))
            .set_json(serde_json::json!({ "assetId": asset.id }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 201, "equipment on hand assigns");
        let stock = inventory_service::find_inventory_for_asset(db, asset.id)
            .await
            .expect("fetch inventory")
            .expect("stock row");
        assert_eq!(stock.quantity, 0, "assigning consumes the unit from stock");

        // Deleting the station hands the consumed unit back — not strands it.
        let req = test::TestRequest::delete()
            .uri(&format!("/api/work-stations/{station_id}"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "DELETE /api/work-stations/{{id}} must be reachable");
        let stock = inventory_service::find_inventory_for_asset(db, asset.id)
            .await
            .expect("fetch inventory")
            .expect("stock row");
        assert_eq!(stock.quantity, 1, "deleting the station returns consumed equipment to stock");

        let req = test::TestRequest::get().uri(&format!("/api/work-stations/{station_id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404, "the station is gone");
    }

    /// One containment answer from PostGIS: does the floor cover this box?
    /// Proves the free-spot endpoint's output instead of trusting it.
    async fn envelope_covers(db: &DatabaseConnection, center: i32, x: i64, y: i64, w: i64, h: i64) -> bool {
        #[derive(FromQueryResult)]
        struct FitsRow {
            fits: bool,
        }
        let stmt = Statement::from_string(
            DbBackend::Postgres,
            format!(
                "SELECT COALESCE(ST_Covers(shape, ST_MakeEnvelope({0}, {1}, {2}, {3}, 0)), FALSE) AS fits FROM work_centers WHERE id = {4}",
                x, y, x + w, y + h, center
            ),
        );
        let rows: Vec<FitsRow> = FitsRow::find_by_statement(stmt).all(db).await.expect("covers check");
        rows.first().map(|r| r.fits).unwrap_or(false)
    }

    /// Placement enforcement (rounds 4/4.5): the free-spot endpoint only hands
    /// back spots PostGIS proves are inside the floor, and station shapes must
    /// fit the floor polygon and clear every other station of that center —
    /// on create and on update alike.
    #[rstest]
    #[tokio::test]
    async fn test_station_placement_enforced(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(db.clone()))
                .configure(crucible_backend::api::work_centers::config)
                .configure(crucible_backend::api::work_stations::config),
        )
        .await;

        // ── free-spot: every seeded center yields a spot inside its floor ──
        let centers = work_centers_service::get_all_work_centers(db)
            .await
            .expect("fetch work centers");
        assert!(!centers.is_empty(), "the seed plants work centers");
        let first = &centers[0];
        let mut first_spot: Option<(i64, i64)> = None;
        for c in &centers {
            let req = test::TestRequest::get()
                .uri(&format!("/api/work-centers/{}/free-spot?width=160&height=100", c.id))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), 200, "every seeded center has a free 160×100 spot");
            let body: serde_json::Value = test::read_body_json(resp).await;
            let x = body["data"]["x"].as_i64().expect("free-spot x");
            let y = body["data"]["y"].as_i64().expect("free-spot y");
            assert!(
                envelope_covers(db, c.id, x, y, 160, 100).await,
                "the free spot ({x}, {y}) must lie inside center {}'s floor",
                c.id
            );
            if first_spot.is_none() {
                first_spot = Some((x, y));
            }
        }
        let (free_x, free_y) = first_spot.expect("at least one center");

        // A box bigger than any floor, and garbage input, answer readably.
        let req = test::TestRequest::get()
            .uri(&format!("/api/work-centers/{}/free-spot?width=5000&height=5000", first.id))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "a 5000×5000 box fits no floor");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert!(body["message"].as_str().unwrap_or_default().contains("No free spot"));

        let req = test::TestRequest::get()
            .uri(&format!("/api/work-centers/{}/free-spot?width=abc&height=100", first.id))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "a non-integer width must be a 422");

        // ── a U-shaped station inside the free-spot box round-trips ─────────
        // The box the endpoint just proved is inside the floor; cutting a slot
        // out of its top edge keeps the ring inside by construction.
        let u_shape = serde_json::json!([
            [free_x, free_y],
            [free_x + 60, free_y],
            [free_x + 60, free_y + 40],
            [free_x + 100, free_y + 40],
            [free_x + 100, free_y],
            [free_x + 160, free_y],
            [free_x + 160, free_y + 100],
            [free_x, free_y + 100],
        ]);
        let post = |code: &str, shape: serde_json::Value| {
            let req = test::TestRequest::post()
                .uri("/api/work-stations")
                .set_json(serde_json::json!({
                    "workCenterId": first.id, "code": code,
                    "name": format!("{code} placement test"), "kind": "bench", "shape": shape,
                }))
                .to_request();
            test::call_service(&app, req)
        };
        let resp = post("WS-PLACE-U-01", u_shape.clone()).await;
        assert_eq!(resp.status(), 201, "a U-shaped ring inside the floor must be accepted");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let u_id = body["data"]["id"].as_i64().expect("U station id");
        assert_eq!(body["data"]["shape"], u_shape, "the response carries the stored ring");

        let req = test::TestRequest::get().uri(&format!("/api/work-stations/{u_id}")).to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["shape"], u_shape, "the ring survives the PostGIS round-trip");

        // ── outside and overlapping rings are 422s ──────────────────────────
        let outside = serde_json::json!([[5000, 5000], [5160, 5000], [5160, 5100], [5000, 5100]]);
        let resp = post("WS-PLACE-BAD-01", outside.clone()).await;
        assert_eq!(resp.status(), 422, "a ring outside the floor must be a 422");

        let resp = post("WS-PLACE-BAD-02", u_shape.clone()).await;
        assert_eq!(resp.status(), 422, "a ring overlapping the U station must be a 422");

        // ── PUT re-validates: dragging outside 422s; the station's own ring passes ──
        let req = test::TestRequest::put()
            .uri(&format!("/api/work-stations/{u_id}"))
            .set_json(serde_json::json!({ "shape": outside }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 422, "PUT dragging a station outside the floor must be a 422");

        let req = test::TestRequest::put()
            .uri(&format!("/api/work-stations/{u_id}"))
            .set_json(serde_json::json!({ "shape": u_shape }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200, "PUT keeping its own ring must pass (self-exclusion)");
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["data"]["shape"], u_shape);

        // ── tool cabinets (spec 2026-12-20 round 3c): `isCabinet` rides the
        // wire, and a shape-less cabinet auto-places as a wall-flush 160×44
        // closet — the next one must dodge it. ──────────────────────────────
        let post_cabinet = |code: &str| {
            let req = test::TestRequest::post()
                .uri("/api/work-stations")
                .set_json(serde_json::json!({
                    "workCenterId": first.id, "code": code,
                    "name": format!("{code} cabinet"), "kind": "cabinet", "isCabinet": true,
                }))
                .to_request();
            test::call_service(&app, req)
        };
        let resp = post_cabinet("WS-CAB-01").await;
        assert_eq!(resp.status(), 201, "a cabinet auto-places wall-flush");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let cab_id = body["data"]["id"].as_i64().expect("cabinet id");
        assert_eq!(body["data"]["is_cabinet"], true, "the created model carries the flag");
        let cab = body["data"]["shape"].as_array().expect("cabinet ring");
        assert_eq!(cab.len(), 4, "the default cabinet box is a rectangle");
        assert_eq!(cab[1][0].as_i64().unwrap() - cab[0][0].as_i64().unwrap(), 160, "the default cabinet is 160 wide");
        assert_eq!(cab[2][1].as_i64().unwrap() - cab[1][1].as_i64().unwrap(), 44, "the default cabinet is 44 deep");

        // The GET wire carries isCabinet in camelCase.
        let req = test::TestRequest::get()
            .uri(&format!("/api/work-stations?work_center_id={}", first.id))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let listed = body["data"]
            .as_array()
            .expect("array")
            .iter()
            .find(|r| r["id"].as_i64() == Some(cab_id))
            .expect("the cabinet is listed");
        assert_eq!(listed["isCabinet"], true, "GET wire is camelCase");

        // A second cabinet in the same center lands somewhere else — the first
        // is an obstacle, not a spot to double-book.
        let resp = post_cabinet("WS-CAB-02").await;
        assert_eq!(resp.status(), 201, "a second cabinet still finds a wall spot");
        let body: serde_json::Value = test::read_body_json(resp).await;
        let cab2 = body["data"]["shape"].as_array().expect("cabinet 2 ring");
        assert_ne!(cab2, cab, "the second cabinet must not overlap the first");
    }
}