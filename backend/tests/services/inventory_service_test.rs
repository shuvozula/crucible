//! Integration tests for the inventory_service module.
//!
//! `test_db` boots a fresh migrated Postgres per test — data migrations
//! included — so every test is self-contained and builds its own asset fixture.
//! Assertions are folded into few fat tests because each one pays a full
//! container boot plus the whole migration chain. The last test is the deliberate
//! exception: it reads the seeded shop floor instead of its own fixture.

use rstest::*;
use crate::common::{test_db, TestDb};

#[cfg(test)]
mod inventory_service_tests {
    use super::*;
    use chrono::Utc;
    use crucible_backend::models::{assets, assets::AssetStatus, inventory};
    use crucible_backend::services::{assets_service, inventory_service};
    use sea_orm::ActiveValue;

    /// Minimal asset fixture — mirrors assets_api_test.rs's helper.
    fn fixture_asset(asset_code: &str, name: &str) -> assets::ActiveModel {
        let now = Utc::now().naive_utc();
        assets::ActiveModel {
            id: ActiveValue::NotSet,
            asset_code: ActiveValue::Set(asset_code.to_string()),
            name: ActiveValue::Set(name.to_string()),
            product_id: ActiveValue::NotSet,
            description: ActiveValue::NotSet,
            category: ActiveValue::NotSet,
            unit_of_measure_id: ActiveValue::Set(1),
            weight: ActiveValue::NotSet,
            dimensions: ActiveValue::NotSet,
            status: ActiveValue::Set(AssetStatus::DesignDraft),
            procurement_type: Default::default(),
            vendor_id: ActiveValue::NotSet,
            version_id: ActiveValue::NotSet,
            cad_drawing: ActiveValue::NotSet,
            cad_drawing_filename: ActiveValue::NotSet,
            unit_cost: ActiveValue::NotSet,
            product_url: ActiveValue::NotSet,
            is_equipment: ActiveValue::NotSet,
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
        }
    }

    fn fixture_inventory(asset_id: i32, quantity: i32) -> inventory::ActiveModel {
        inventory::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(asset_id),
            quantity: ActiveValue::Set(quantity),
            quantity_allocated: ActiveValue::Set(0),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        }
    }

    /// CRUD round-trip, the 1:1 guard, and the cascade that removes a stock row
    /// with its asset.
    #[rstest]
    #[tokio::test]
    async fn test_inventory_crud_unique_and_cascade(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let asset = assets_service::create_asset(db, &fixture_asset("INV-SVC-001", "Stocked Widget"))
            .await
            .expect("Failed to create asset fixture");

        // ── create ────────────────────────────────────────────────────────
        let row = inventory_service::create_inventory(db, &fixture_inventory(asset.id, 10))
            .await
            .expect("Failed to create inventory row");
        assert_eq!(row.asset_id, asset.id);
        assert_eq!(row.quantity, 10);

        // ── read ──────────────────────────────────────────────────────────
        let by_id = inventory_service::get_inventory_by_id(db, row.id)
            .await
            .expect("Failed to read by id");
        assert!(by_id.is_some());

        let by_asset = inventory_service::find_inventory_for_asset(db, asset.id)
            .await
            .expect("Failed to look up by asset");
        assert_eq!(by_asset.map(|r| r.id), Some(row.id));

        // ── 1:1 — uq_inventory_asset_id rejects a second row for one asset ──
        assert!(
            inventory_service::create_inventory(db, &fixture_inventory(asset.id, 99)).await.is_err(),
            "uq_inventory_asset_id should reject a second inventory row on the same asset"
        );

        // ── update: both counts move together ─────────────────────────────
        let updated = inventory_service::update_inventory_counts(db, row.id, 42, 17)
            .await
            .expect("Failed to update counts")
            .expect("Row should exist");
        assert_eq!(updated.quantity, 42);
        assert_eq!(updated.quantity_allocated, 17);
        assert_eq!(updated.asset_id, asset.id, "asset_id must survive an update untouched");

        // Updating a row that is not there answers None, not an error.
        assert!(inventory_service::update_inventory_counts(db, i32::MAX, 1, 0).await.unwrap().is_none());

        // ── list ──────────────────────────────────────────────────────────
        let all = inventory_service::get_all_inventory(db).await.expect("Failed to list");
        assert!(all.iter().any(|r| r.id == row.id));

        // ── delete ────────────────────────────────────────────────────────
        assert!(inventory_service::delete_inventory(db, row.id).await.expect("Failed to delete"));
        assert!(!inventory_service::delete_inventory(db, row.id).await.expect("Second delete should report false"));

        // ── cascade: dropping the asset takes its stock row with it ───────
        let second = assets_service::create_asset(db, &fixture_asset("INV-SVC-002", "Cascade Widget"))
            .await
            .expect("Failed to create cascade fixture");
        let orphan = inventory_service::create_inventory(db, &fixture_inventory(second.id, 3))
            .await
            .expect("Failed to create cascade inventory row");
        assets_service::delete_asset(db, second.id).await.expect("Failed to delete asset");
        assert!(
            inventory_service::get_inventory_by_id(db, orphan.id).await.expect("Failed to read after cascade").is_none(),
            "fk_inventory_asset_id is ON DELETE CASCADE — the stock row should be gone with its asset"
        );

        let _ = assets_service::delete_asset(db, asset.id).await;
    }

    /// The seeded shop floor. `test_db` runs the whole migration chain, seed
    /// migrations included, so this is the check on `d20261212_017`: every seeded
    /// asset has a row, and the counts are the BOM-derived ones rather than
    /// whatever a mistyped `CASE asset_code WHEN …` arm silently drops to
    /// `ELSE 0`.
    #[rstest]
    #[tokio::test]
    async fn test_seed_inventory_counts(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let rows = inventory_service::get_all_inventory(db).await.expect("Failed to list seeded stock");
        let seeded = assets_service::get_all_assets(db).await.expect("Failed to list seeded assets");

        // Inventory:Assets is 1:1 — a row for every planted asset, and none for
        // an asset no migration planted.
        assert_eq!(rows.len(), seeded.len(), "every asset should have exactly one stock row");
        assert_eq!(
            seeded.len(),
            145,
            "d015 (39) + d019 engine (19) + d020 first-stage/vehicle (10) + d029 equipment (31) + d037 tooling (46)"
        );

        let id_of = |code: &str| -> i32 {
            match seeded.iter().find(|a| a.asset_code == code) {
                Some(a) => a.id,
                None => panic!("{code} should be seeded by d015"),
            }
        };
        let qty_of = |code: &str| -> i32 {
            let id = id_of(code);
            match rows.iter().find(|r| r.asset_id == id) {
                Some(r) => r.quantity,
                None => panic!("{code} has no stock row"),
            }
        };

        // The one stocked MAKE sub-assembly, plus margin on fasteners and bulk.
        assert_eq!(qty_of("ASSET-050"), 6, "Fairing Hinge Bracket — the shallowest stocked sub-assembly");
        assert_eq!(qty_of("ASSET-022"), 64, "Hex Bolt M6 — 60 + 4 packs for the engine frame");
        assert_eq!(qty_of("ASSET-035"), 300, "Shielded Wire — 250 FT needed, bulk margin");

        // Full-rocket re-derivation (d021): the shared fasteners/actuators grow
        // for the first-stage + engine draw, and the new stocked leaves land at
        // their BOM-derived counts. (Make assets and unpriced leaves read 0.)
        assert_eq!(qty_of("ASSET-024"), 72, "Stage Separation Nut — 48 + 24 for the first stage");
        assert_eq!(qty_of("ASSET-028"), 10, "Servo Motor — 2 + 8 grid-fin hinge actuators");
        assert_eq!(qty_of("ASSET-067"), 1, "Gimbal Actuator — big-ticket one-off");
        assert_eq!(qty_of("ASSET-076"), 110, "Regen Cooling Tubing — 90 FT needed, bulk margin");
        assert_eq!(qty_of("ASSET-083"), 10, "2219 Aluminium Sheet — 8 needed, +margin");
        assert_eq!(qty_of("ASSET-086"), 1, "Engine Mount Ring — big-ticket one-off");

        // Unpriced ⇒ the purchase was never finalized ⇒ nothing can have been received.
        for code in ["ASSET-029", "ASSET-033", "ASSET-036", "ASSET-044", "ASSET-046"] {
            assert_eq!(qty_of(code), 0, "{code} is unpriced in d015, so it cannot be on hand");
        }

        // The other nine make assets are built to order, not stocked.
        assert_eq!(qty_of("ASSET-048"), 0);

        // Shelf stock reserves nothing until a Work Order exists, so the seed must
        // not invent a commitment no order is behind. The placed registries are
        // the exception: d029 §2 and d037 Pass 3 commit each machine/tool unit to
        // the work-center station it stands at, which is a real commitment.
        let placed_ids: std::collections::HashSet<i32> = seeded
            .iter()
            .filter(|a| a.is_equipment || a.category.as_deref() == Some("Tooling"))
            .map(|a| a.id)
            .collect();
        assert!(
            rows.iter()
                .filter(|r| !placed_ids.contains(&r.asset_id))
                .all(|r| r.quantity_allocated == 0),
            "a seeded reservation on shelf stock would be a fake one"
        );
    }
}