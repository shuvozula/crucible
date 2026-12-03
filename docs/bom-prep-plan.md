# Prep for BOMs — Implementation Plan

## Context

The MBOM system currently stores critical relationships as loose strings/integers without database constraints:
- `mbom_items.unit_of_measure` is `Option<String>` (free-form text, no FK)
- `mbom_items.bom_level` is plain `i32` (no enum enforcement)
- `mbom_items.component_asset_id` has a Rust relation but **no database FK constraint**
- `Assets` lacks `procurement_type`, `vendor_id`, and version tracking

This plan adds proper FK constraints, new reference tables, database-backed enums, and updates backend models/services/APIs/frontend.

---

## Phase 1: New Model Files (Create)

### 1A. `backend/src/models/vendors.rs` (new)
- Fields: `id: i32` (PK), `vendor_name: String`, `description: Option<String>`, `approved_vendor: bool`
- Relations: `has_many -> Assets` (via `assets.vendor_id`)
- DTOs: `CreateVendor`, `UpdateVendor` (matching existing pattern)
- Pattern: matches `unit_of_measures.rs` (no enum, plain columns)

### 1B. `backend/src/models/reference_designators.rs` (new)
- Fields: `id: i32` (PK), `designator_code: String`, `category: String`
- Category values (seeded): `Electronics`, `Mechanical`, `Piping`, `Electrical`, `Packaging`, `Hydraulic`, `Pneumatic`
- Seed data (comprehensive list of 60+ designators):

  **Electronics:**
  `R1-R100` (Resistors), `C1-C100` (Capacitors), `L1-L50` (Inductors), `D1-D50` (Diodes),
  `Q1-Q50` (Transistors), `U1-U100` (ICs/Chips), `J1-J30` (Connectors), `F1-F20` (Fuses),
  `SW1-SW20` (Switches), `LED1-LED50` (LEDs), `BZ1-BZ10` (Buzzers), `XT1-XT10` (Crystal Oscillators)

  **Mechanical:**
  `BM-1` through `BM-20` (Bubble Notes/Callouts), `GD-1` through `GD-20` (Geometric Tolerances),
  `SM-1` through `SM-10` (Section Marks)

  **Piping/Electrical/Packaging/Hydraulic/Pneumatic:**
  `PV-1` through `PV-50` (Piping Valves), `VL-1` through `VL-20` (Valves),
  `PT-1` through `PT-30` (Piping Tees/Reducers), `EL-1` through `EL-20` (Electrical Conduits),
  `PA-1` through `PA-20` (Packaging Assembly Marks), `HY-1` through `HY-20` (Hydraulic),
  `PN-1` through `PN-20` (Pneumatic)

- DTOs: `CreateReferenceDesignator`, `UpdateReferenceDesignator`

### 1C. `backend/src/models/asset_versions.rs` (new)
- Fields: `id: i32` (PK), `version_string: String`, `format_type: String` (e.g., "semver", "gitflow", "calendar", "build"), `description: Option<String>`
- Format types (seeded): `SemVer` (v1.2.3), `GitFlow` (feature-123), `Calendar` (2024.01), `Build` (BUILD-001)
- Seed 10+ version format entries
- DTOs: `CreateAssetVersion`, `UpdateAssetVersion`

### 1D. Update `backend/src/models/mod.rs`
Add:
```rust
pub mod vendors;
pub mod reference_designators;
pub mod asset_versions;
```

---

## Phase 2: Update Existing Models

### 2A. `backend/src/models/mbom_items.rs` — 3 changes

**Change 1: `unit_of_measure` → `unit_of_measure_id: Option<i32>`**
- Change field type from `Option<String>` to `Option<i32>`
- Add `UnitOfMeasure` relation (already exists as `has_one` on UOM → assets, but need the reverse `belongs_to` on mbom_items)
- The `Related<UnitOfMeasure>` impl needs updating (currently mbom_items has no relation to UOM)
- Update `CreateMbomItem` and `UpdateMbomItem` structs

**Change 2: Add `reference_designator_id: Option<i32>`**
- Add field to Model, CreateMbomItem, UpdateMbomItem
- Add `ReferenceDesignator` relation (belongs_to)
- Add `Related<reference_designators::Entity>` impl

**Change 3: `bom_level` stays as integer but add BOMLevel enum**
- Add enum: `BOMLevel` (see below)
- The column stays INTEGER in DB, but use PostgreSQL ENUM type via `exec_raw_sql`
- The Rust enum maps via Display for JSON serialization, integer for DB storage

**BOMLevel enum** (3 levels, user approved — PurchasedComponent removed to avoid overlap with Asset.procurement_type):
```
FinalProduct (0)     // the end product, top of BOM tree
SubAssembly (1)       // top-level sub-assembly
Part (2)              // a part/component (whether bought, made, or outsourced)
```

### 2B. `backend/src/models/assets.rs` — 3 field additions

Add to Model struct:
- `procurement_type: String` — stored as text enum ("buy", "make", "outsource")
- `vendor_id: Option<i32>` — FK to vendors.id
- `version_id: Option<i32>` — FK to asset_versions.id

Update Relation enum:
- Add `Vendor` (belongs_to Vendors)
- Add `AssetVersion` (belongs_to AssetVersions)

Update `CreateAsset` / `UpdateAsset` DTOs with new fields.

**ProcurementType enum** (matches user's suggestion):
```
Buy (0)      // buy off-the-shelf
Make (1)     // make in-house
Outsource (2) // outsource to contract manufacturer
```

### 2C. Update `backend/src/models/mboms.rs`
- Add `ReferenceDesignator` relation? (Maybe not needed — reference designators belong to items, not the BOM itself)
- Keep as-is for now (mboms is a container for items)

---

## Phase 3: Migrations (Update)

### 3A. `backend/src/migration/m20240101_001_consolidated_schema.rs`

This is a **single** consolidated migration. Changes needed in `do_up()`:

1. **Create PostgreSQL ENUM types** via `exec_raw_sql()`:
   ```sql
   CREATE TYPE bom_level_type AS ENUM ('FinalProduct', 'SubAssembly', 'Part', 'SubComponent', 'RawMaterial', 'PurchasedComponent', 'Software', 'Consumable');
   CREATE TYPE procurement_type_enum AS ENUM ('Buy', 'Make', 'Outsource');
   ```

2. **Create new tables**:
   - `vendors` table (id, vendor_name, description, approved_vendor)
   - `reference_designators` table (id, designator_code, category)
   - `asset_versions` table (id, version_string, format_type, description)

3. **Alter mbom_items table**:
   - Change `unit_of_measure` (VARCHAR) → `unit_of_measure_id` (INTEGER) via raw SQL
   - Add `reference_designator_id` INTEGER column
   - Change `bom_level` (INTEGER) column type to `bom_level bom_level_type` (enum type)

4. **Alter assets table**:
   - Add `procurement_type` VARCHAR(50) column (default 'Make')
   - Add `vendor_id` INTEGER column
   - Add `version_id` INTEGER column

5. **Add foreign keys**:
   - `fk-mbom_items-unit_of_measure_id` → unit_of_measures(id)
   - `fk-mbom_items-reference_designator_id` → reference_designators(id)
   - `fk-mbom_items-component_asset_id` → assets(id) [DB constraint was missing — add now]
   - `fk-assets-vendor_id` → vendors(id) [conditional: Buy/Outsource requires non-NULL]
   - `fk-assets-version_id` → asset_versions(id)

   **Note on conditional vendor_id**: The DB column stays `INTEGER NULL` (PostgreSQL can't express conditional NOT NULL). Enforce at the API layer: reject POST/PUT for assets with `procurement_type IN ('Buy', 'Outsource')` and `vendor_id IS NULL` with a 422 error.

6. **Seed data**:
   - Vendors: 10 sample vendors (mix of approved/not approved)
   - ReferenceDesignators: 60+ entries (from Phase 1B)
   - AssetVersions: 10+ version formats
   - Update existing assets: set `procurement_type = 'Make'` (backward compatible)
   - Update existing mbom_items: set `unit_of_measure_id` based on matching UOM codes, `bom_level` based on existing integers

7. **do_down()**: Drop new tables in reverse order, drop enum types, reverse column changes

### 3B. `backend/src/migration/mod.rs`
- Already exports `exec_raw_sql` — no change needed
- No new migration file needed (single consolidated approach)

---

## Phase 4: Services (Create/Update)

### 4A. Create new service files:

- **`backend/src/services/vendors_service.rs`**:
  - `get_all_vendors()`, `get_vendor_by_id()`, `create_vendor()`, `update_vendor()`, `delete_vendor()`

- **`backend/src/services/reference_designators_service.rs`**:
  - `get_all_reference_designators()`, `get_reference_designator_by_id()`, `get_by_category()`
  - `get_designators_for_category(category: &str)` — for frontend dropdowns

- **`backend/src/services/asset_versions_service.rs`**:
  - `get_all_asset_versions()`, `get_asset_version_by_id()`, `get_by_format_type()`

### 4B. Update existing services:

- **`backend/src/services/mbom_items_service.rs`**:
  - Add `get_mbom_item_with_relations()` — returns item + UOM + Asset + ReferenceDesignator + BOMLevel label
  - Update existing CRUD to use new field names/types

- **`backend/src/services/assets_service.rs`**:
  - Add `get_asset_with_vendor()` and `get_asset_with_version()` if needed

---

## Phase 5: API Routes (Create/Update)

### 5A. Create new API files:

- **`backend/src/api/vendors.rs`**:
  - `GET /api/vendors` — list all vendors
  - `GET /api/vendors/{id}` — get by ID
  - `POST /api/vendors` — create vendor
  - `PUT /api/vendors/{id}` — update vendor
  - `DELETE /api/vendors/{id}` — delete vendor

- **`backend/src/api/reference_designators.rs`**:
  - `GET /api/reference-designators` — list all (for dropdown)
  - `GET /api/reference-designators/{id}` — get by ID
  - `GET /api/reference-designators/categories` — get unique categories

- **`backend/src/api/asset_versions.rs`**:
  - `GET /api/asset-versions` — list all (for dropdown)
  - `GET /api/asset-versions/{id}` — get by ID
  - `GET /api/asset-versions/formats` — get unique format types

### 5B. Update existing API files:

- **`backend/src/api/mbom_items.rs`**:
  - Keep existing GET endpoints (update to handle new field names)
  - Add `POST /api/mbom-items` (create)
  - Add `PUT /api/mbom-items/{id}` (update)
  - Add `DELETE /api/mbom-items/{id}` (delete)
  - Add `GET /api/mbom-items/{id}/relations` (with UOM + Asset + RefDesignator)

- **`backend/src/api/mboms.rs`**:
  - Add POST/PUT/DELETE routes (currently GET-only)

- **`backend/src/api/assets.rs`**:
  - Update to handle new fields (procurement_type, vendor_id, version_id)
  - Add validation: if `procurement_type IN ('Buy', 'Outsource')` then `vendor_id` MUST be non-NULL (422 error)
  - Add `PUT /api/assets/{id}` if not present

### 5C. Register routes in main API config (check `backend/src/api/mod.rs` or main.rs)

---

## Phase 6: Frontend (Update)

### 6A. `frontend/src/types/index.ts`

Update `BOMItem` interface:
```typescript
export interface BOMItem {
  id: number;
  mbomId: number;
  componentAssetId?: number;
  quantity: number;
  unitOfMeasureId?: number;       // was unitOfMeasure: string
  bomLevel: 'FinalProduct' | 'SubAssembly' | 'Part';
  sequenceNumber?: number;
  notes?: string;
  referenceDesignatorId?: number;
  // Relations (optional, loaded on demand):
  unitOfMeasure?: { id: number; code: string; name: string };
  componentAsset?: { id: number; assetCode: string; name: string; procurementType?: string; vendorName?: string };
  referenceDesignator?: { id: number; designatorCode: string; category: string };
  bomLevelLabel?: string;          // human-readable label
}

export interface Vendor {
  id: number;
  vendorName: string;
  description?: string;
  approvedVendor: boolean;
}

export interface ReferenceDesignator {
  id: number;
  designatorCode: string;
  category: string;
}

export interface AssetVersion {
  id: number;
  versionString: string;
  formatType: string;
  description?: string;
}
```

Update `Asset` interface:
```typescript
export interface Asset {
  // existing fields...
  procurementType?: 'Buy' | 'Make' | 'Outsource';
  vendorId?: number;
  vendorName?: string;
  versionId?: number;
}
```

### 6B. `frontend/src/services/api.ts`

Add API methods:
```typescript
vendors: {
  getAll: () => fetch('/api/vendors').then(r => jsonResponse<any[]>(r)),
  getById: (id: number) => fetch(`/api/vendors/${id}`).then(r => jsonResponse<any>(r)),
  create: (data: Record<string, unknown>) => /* POST */,
  update: (id: number, data: Record<string, unknown>) => /* PUT */,
  delete: (id: number) => /* DELETE */,
},
referenceDesignators: {
  getAll: () => fetch('/api/reference-designators').then(r => jsonResponse<any[]>(r)),
  getCategories: () => fetch('/api/reference-designators/categories').then(r => jsonResponse<any[]>(r)),
},
assetVersions: {
  getAll: () => fetch('/api/asset-versions').then(r => jsonResponse<any[]>(r)),
  getFormats: () => fetch('/api/asset-versions/formats').then(r => jsonResponse<any[]>(r)),
},
```

Update `mboms` and `mbom_items` API to include POST/PUT/DELETE.

### 6C. `frontend/src/pages/BOMManagement.tsx`
- Upgrade from stub DataPage to full CRUD interface
- Add BOM item form with:
  - Unit of Measure dropdown (populated from UOMs API)
  - Component Asset dropdown
  - BOM Level dropdown (enum labels)
  - Reference Designator dropdown (filtered by category)
  - Quantity, Sequence Number, Notes fields

---

## Phase 7: Tests (Create/Update)

### 7A. New test files:

- **`backend/tests/services/vendors_service_test.rs`** — CRUD + relation to Assets
- **`backend/tests/services/reference_designators_service_test.rs`** — CRUD + category filtering
- **`backend/tests/services/asset_versions_service_test.rs`** — CRUD + format type filtering
- **`backend/tests/api/vendors_api_test.rs`** — HTTP endpoints

### 7B. Updated test files:

- **`backend/tests/services/mbom_items_service_test.rs`**:
  - Update all tests for new field names (`unit_of_measure_id`, `reference_designator_id`)
  - Add tests for new relations (find_related UOM, Asset, ReferenceDesignator)
  - Add tests for BOMLevel enum values (all 8 variants)
  - Test FK constraint violations

- **`backend/tests/services/assets_service_test.rs`**:
  - Add tests for `procurement_type` (Buy/Make/Outsource)
  - Add tests for vendor_id relation
  - Add tests for version_id relation

- **`backend/tests/mod.rs`**:
  - Add new test module registrations

---

## File Change Summary

### Created (New files):
| File | Purpose |
|------|---------|
| `backend/src/models/vendors.rs` | Vendor model |
| `backend/src/models/reference_designators.rs` | Reference Designator model |
| `backend/src/models/asset_versions.rs` | Asset Version model |
| `backend/src/services/vendors_service.rs` | Vendor CRUD service |
| `backend/src/services/reference_designators_service.rs` | Ref Designator service |
| `backend/src/services/asset_versions_service.rs` | Asset Version service |
| `backend/src/api/vendors.rs` | Vendor API routes |
| `backend/src/api/reference_designators.rs` | Ref Designator API routes |
| `backend/src/api/asset_versions.rs` | Asset Version API routes |
| `backend/tests/services/vendors_service_test.rs` | Vendor tests |
| `backend/tests/services/reference_designators_service_test.rs` | Ref Designator tests |
| `backend/tests/services/asset_versions_service_test.rs` | Asset Version tests |
| `backend/tests/api/vendors_api_test.rs` | Vendor API tests |

### Modified (Existing files):
| File | Changes |
|------|---------|
| `backend/src/models/mod.rs` | Add 3 new module exports |
| `backend/src/models/mbom_items.rs` | Change 3 fields, add 2 relations, add BOMLevel enum |
| `backend/src/models/assets.rs` | Add 3 fields (procurement_type, vendor_id, version_id), add 2 relations, add ProcurementType enum |
| `backend/src/migration/m20240101_001_consolidated_schema.rs` | Add 3 new tables, 2 enum types, FK constraints, seed data, alter columns |
| `backend/src/api/mbom_items.rs` | Add POST/PUT/DELETE routes, update GETs for new fields |
| `backend/src/api/mboms.rs` | Add POST/PUT/DELETE routes (was GET-only) |
| `backend/src/api/assets.rs` | Update for new fields |
| `backend/src/api/mod.rs` or main.rs | Register new route modules |
| `backend/src/services/mbom_items_service.rs` | Add relation loading, update field types |
| `backend/src/services/assets_service.rs` | Add vendor/version relations |
| `backend/tests/mod.rs` | Register new test modules |
| `backend/tests/services/mbom_items_service_test.rs` | Update for new fields, add relation tests |
| `backend/tests/services/assets_service_test.rs` | Add procurement_type/vendor/version tests |
| `frontend/src/types/index.ts` | Update BOMItem, Asset interfaces; add new types |
| `frontend/src/services/api.ts` | Add API methods for new endpoints, CRUD for mbom_items |
| `frontend/src/pages/BOMManagement.tsx` | Full CRUD UI with dropdowns |

---

## Execution Order (Dependencies)

```
1. Phase 1: Create new model files (vendors, reference_designators, asset_versions)
2. Phase 2: Update existing models (mbom_items, assets) + add enums
3. Phase 3: Update migration (new tables, enum types, FK constraints, seed data)
4. Phase 4: Create new services + update existing services
5. Phase 5: Create new API routes + update existing API routes
6. Phase 6: Frontend types + API service + pages
7. Phase 7: Tests (new + updated)
```

Each phase depends on the previous. Models define the contract; migration backs it with DB; services implement business logic; APIs expose it; frontend consumes it; tests verify it.

---

## Risk Notes

1. **Consolidated migration**: The single migration file is ~700+ lines. Adding 3 new tables, 2 enum types, 4 column alterations, and FK constraints increases complexity. Careful ordering is critical.

2. **Data migration**: Existing `mbom_items` rows with string `unit_of_measure` values (e.g., "each", "units") need to be mapped to the correct `unit_of_measures.id` during migration. Existing `bom_level` integers (0, 1, 2) need to map to the new enum values.

3. **Component Asset FK**: The Rust model already has `Relation::ComponentAsset` but the database has no FK constraint. This means orphaned records exist. The migration must add the FK constraint, which may fail if orphaned records exist — need to handle during migration.

4. **Backward compatibility**: Setting `procurement_type = 'Make'` as default for existing assets ensures no breaking changes. Existing assets will have `vendor_id = NULL` (valid since their type is 'Make').

5. **component_asset_id is already Option<i32>**: The field exists and the relation exists at the Rust level. The DB simply never got the FK constraint — adding it now (just `alter_table().add_foreign_key()` in migration). Pre-existing orphaned records (component_asset_id pointing to non-existent assets) will cause the FK add to fail — the migration should SET orphaned IDs to NULL first.

6. **BOMLevel reduced to 3**: Simplified from 8 to 3 (FinalProduct, SubAssembly, Part). PurchasedComponent removed to avoid overlap with Asset.procurement_type. If deeper nesting (SubComponent) or special types (RawMaterial, Software, Consumable) are needed later, they can be added as enum variants without breaking existing data.

7. **Conditional vendor_id enforcement**: PostgreSQL doesn't support conditional constraints based on another column's value. The validation happens in the API layer with 422 errors.
