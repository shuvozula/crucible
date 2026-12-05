# Unit of Measure Dropdown for Asset Forms

## Context

Currently the Asset Create/Edit forms have a plain text input for "Unit of Measure" (placeholder: `e.g. Each`). The backend stores it as a nullable `INTEGER` with no FK. Users can type anything, creating orphan references. This plan makes UOM a required dropdown populated from the `unit_of_measures` table.

## What Already Exists (Reuse)

- `get_all_uoms()` and `get_uom_by_id()` services in `backend/src/services/unit_of_measures_service.rs`
- `/api/unit-of-measures` endpoints (GET, POST, DELETE) in `backend/src/api/unit_of_measures.rs`
- Frontend `api.unitOfMeasures.getAll()` at `frontend/src/services/api.ts:84`
- 15+ seed UOMs (EA/Each, KG/Kilogram, M/Meter, etc.) in `m20240101_001_consolidated_schema.rs`
- Category + Status dropdowns in Assets.tsx (lines 353-383) — the pattern to follow

---

## Migration Architecture

Migrations are organized into two categories in `backend/src/migration/mod.rs`:

1. **Schema migrations** (M prefix) — create/alter tables, ENUMs, FK constraints, column changes
2. **Data migrations** (D prefix) — seed/reference data inserts, **always run last**

Seed data is the final step, always executed after all schema migrations complete.

Order: `m20240101_001` → `m20250101_002` → `m20250601_003` (schema) → `d20250101_001` (seed data, last)

---

## Changes Made

### 1. Migration: `m20250601_003_asset_uom_required.rs` (NEW)

Code-based backfill (no hardcoded IDs) + NOT NULL:
```sql
-- Assets with weight get KG (looked up by code)
UPDATE assets SET unit_of_measure_id = (SELECT id FROM unit_of_measures WHERE code = 'KG')
WHERE unit_of_measure_id IS NULL AND weight IS NOT NULL;

-- Others get EA (looked up by code, fallback to 1)
UPDATE assets SET unit_of_measure_id = COALESCE((SELECT id FROM unit_of_measures WHERE code = 'EA'), 1)
WHERE unit_of_measure_id IS NULL;

-- Make NOT NULL
ALTER TABLE assets ALTER COLUMN unit_of_measure_id SET NOT NULL;
```

No FK constraint here — that's added in the seed data migration which runs later.

### 2. Backend Model: `backend/src/models/assets.rs`

Model: `unit_of_measure_id: Option<i32>` → `unit_of_measure_id: i32`
CreateAsset DTO: `unit_of_measure_id: Option<i32>` → `unit_of_measure_id: i32`
UpdateAsset DTO: kept as `Option<i32>` (optional for partial updates)

### 3. Backend API: `backend/src/api/assets.rs`

- **create_asset**: `unitOfMeasureId` is now **required** (returns 400 if missing)
- **update_asset**: `unitOfMeasureId` remains **optional** (partial update)
- **get_asset_by_id**: now returns `unitOfMeasureId` in the response (camelCase)
- **get_assets** (list): now returns `unitOfMeasureId` in the response (camelCase)

### 4. Backend Tests

**Files:** `backend/tests/services/assets_service_test.rs`, `backend/tests/api/assets_api_test.rs`

All `unit_of_measure_id: ActiveValue::NotSet` → `ActiveValue::Set(1)` (EA/Each as default)
All `unit_of_measure_id: None` → `1`
All assertions `asset.unit_of_measure_id.is_none()` → `assert_eq!(asset.unit_of_measure_id, 1)`
All assertions `asset.unit_of_measure_id, Some(1)` → `asset.unit_of_measure_id, 1`

### 5. Frontend: `frontend/src/pages/Assets.tsx`

- Form state: `unitOfMeasure: string` → `uomId: number` (default: 1)
- Fetch UOMs on mount via `api.unitOfMeasures.getAll()`
- Text input replaced with `<select>` dropdown showing `code — name` (e.g., "EA — Each")
- Submit: `payload.unitOfMeasureId = form.uomId` (always sent, numeric)

### 6. Frontend Type: `frontend/src/types/index.ts`

`AssetFull.unitOfMeasure?: string` → `AssetFull.unitOfMeasureId?: number`

---

## Files Modified

| File | Change |
|------|--------|
| `backend/src/migration/m20250601_003_asset_uom_required.rs` | NEW: Schema migration (backfill + NOT NULL) |
| `backend/src/migration/mod.rs` | Register new migration in schema section |
| `backend/src/migration/d20250101_001_db_seed_data.rs` | Renamed from `m20250101_003_seed_data.rs` |
| `backend/src/models/assets.rs` | Model + CreateAsset: `unit_of_measure_id: i32` |
| `backend/src/api/assets.rs` | Create: required, responses: include unitOfMeasureId |
| `backend/tests/services/assets_service_test.rs` | All tests: `ActiveValue::Set(1)` |
| `backend/tests/api/assets_api_test.rs` | All tests: `ActiveValue::Set(1)` |
| `frontend/src/pages/Assets.tsx` | Text input → dropdown, `uomId: number` |
| `frontend/src/types/index.ts` | `AssetFull.unitOfMeasureId?: number` |

---

## Verification

1. Reindex: `docker compose -f docker-compose.yml up -d --force-recreate qdrant-indexer && docker wait qdrant-code-indexer`
2. Reindex Qdrant (new files)
3. `cargo check` in devcontainer
4. Run backend tests
5. Verify API: GET /api/unit-of-measures returns entries
6. Verify API: POST /api/assets with unitOfMeasureId succeeds
7. Verify API: GET /api/assets/{id} returns unitOfMeasureId
8. Frontend: Navigate to Asset form, verify 15 UOM options in dropdown
9. Create/edit an asset with selected UOM, verify persistence
