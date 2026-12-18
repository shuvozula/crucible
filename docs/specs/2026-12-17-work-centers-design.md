# Work Centers — floor plans, work-stations, equipment & routes

**Date:** 2026-12-17 · **Branch:** `feature/work-centers` · **Status:** approved plan → implementation · **amended 2026-12-18**

The MES tracks parts, BOMs, inventory and orders but has no **spatial or routing layer**:
where work physically happens, what equipment sits where, and the path an engineer walks to
build a part. This feature adds that layer — polygon work-centers, positioned work-stations
holding equipment (tracked as Assets), and **routes**: the DAG of station visits to build a
part, with trip costs on edges and lead times on steps. Route *optimization* (Dijkstra/A*)
is future ERP scope; this feature only **captures** the graph so ERP is less of a lift later.

Precedents: `docs/specs/2026-12-12-cage-lots-design.md`, `docs/specs/2026-12-13-full-rocket-dataset-spec.md`.

---

## Amendment 2026-12-18 (post-implementation feedback)

User review shipped three corrections; all landed as **in-place edits of the uncommitted
feature** (no new migrations — the DB is recreated each time). The sections below are fixed
in place; this amendment is the record of what changed and why.

1. **Equipment is a tag, not a category** (supersedes decision 3). `equipment` leaves
   `ASSET_CATEGORIES`/backend categories (now 3); the 31 shop-equipment assets (ASSET-087..117)
   get `category='production'` + `is_equipment=TRUE` + status `'completed'` (`released_to_production`
   is a part_design status and would pile them into the board's "Other" lane). The Assets page
   shows one teal `EQUIPMENT_TAG` bubble (`#2dd4bf`, `constants/categoryMap.ts`) next to the
   category bubble wherever category bubbles render: list Category column, detail Category row,
   genealogy category cell, swimlane card + panel. `isEquipment` is **read-only** on the wire —
   the seed decides it; the work-center station picker filters `isEquipment === true`.
2. **Routes drop the asset link** (supersedes decision 4). `routes.asset_id`, the model
   relation, the `?asset_id=` filter and the asset fields on the wire are gone. Routes are
   station graphs that bind to work-orders when those exist ("defining arbitrary routes doesn't
   make sense; they need to be for work-orders"). The toolbar's part-selector becomes a route
   picker over all routes; the New-route dialog is code + name. Seeded route names stay — they
   describe work, not a link.
3. **Deselect fix.** Clicking the floor (room node or pane) clears station/route selection —
   a no-op while a route draft is open (the edit panel owns Cancel/Save).

### Amendment 2026-12-18 — round 2 (routes ripped out; UX conventions)

Supersedes items 2–3's route UI. Reviewer ruling: "Routes shouldn't be a selectable option,
they come with a Work-Order, which is out of scope." The **whole routes layer** is gone,
in place: m028's tables, the d031 seed, models/services/API/tests, and the frontend client,
types, picker, graph editor and map overlay. Route display returns with Work-Orders. Same
round, all in-place frontend edits:

4. **Station `description`** — nullable column (m028 edit), model field, create/update on the
   wire, drawer row; the edit dialog gained a Description field.
5. **Add-Station is a page** (`/work-centers/{id}/stations/new`, the house `/boms/new`
   pattern), entered from a primary "+ New Station" button; save computes a free spot and
   creates the row. *Superseded round 3 — inline create card on the canvas, see below.*
6. **Station details are a side-window drawer** (AssetBoard backdrop + fixed right panel,
   same as the swimlane card drawer), not a static side panel; labeled `Name:`/`Description:`
   rows.
7. **Detail header follows the Assets/BOM convention**: plain back link + h2 `Work Centers |
   {code} {name}` (violet pipe); the toolbar row is gone.
8. **Map**: `fitBounds` padding 24 **px** (0.1 read as zero gap — walls touched the viewport
   edge); station fonts one step up (code text-sm, name text-xs, chips text-[10px]) — *font
   values superseded round 3.*

### Amendment 2026-12-18 — round 3 (screenshot feedback: inline station create, equipment consumption, layout & fonts)

Second screenshot pass, same in-place discipline:

9. **Inline station create card** (supersedes item 5). `/work-centers/{id}/stations/new` and
   the create page are gone: "+ New Station" drops a Cages-style violet draft card on the
   canvas at the next free grid spot (uncontrolled code/name/kind inputs, Enter commits,
   discard button; empty commit discards silently, partial commit surfaces a validation
   error; a failed create keeps the card so the code can be corrected). Created stations
   default to 160×100.
10. **Installed equipment is consumed stock** (user note 2026-12-18). Assigning an equipment
    asset to a station decrements its aggregate `inventory.quantity` — 422 when none is on
    hand — and unassigning returns one unit (best effort: the assignment is gone either way).
    The station equipment picker lists only equipment with stock on hand (client-side join
    with `api.inventory.getAll()`, no new endpoint). Seed: d030 §4 decrements the aggregate
    for all 31 installed equipment (down() mirrors with +1 before the deletes), so the demo
    picker starts empty until units are unassigned; ledger serials are untouched.
11. **Fonts one more step up + stations regridded** (supersedes item 8's font values;
    screenshot: "too small font", "too close to corners"). Node icon h-5 w-5, code text-base
    semibold, name text-sm, chips text-xs. d030 station positions regridded into aligned rows
    per center with ≥40px wall margins and clear of the polygon notches.

### Amendment 2026-12-18 — rounds 4 & 4.5 (PostGIS shapes; stations are polygons)

Bug report: a new station could land **outside the floor polygon** — the frontend's bbox
scan never checked containment and the backend validated nothing. User decision: install
PostGIS and let the database compute placement ("leverage the database"); follow-up scope
change: **both** floors and stations store their outlines as polygons — "the polygon is not
always rectangular, could be a U-shaped work-station." Same in-place discipline; the DB is
recreated each deployment.

12. **Round 4 — `work_centers.polygon` (JSONB) → `shape geometry(Polygon, 0)`** (supersedes
    decision 5 and §3's column). SRID **0**, not 4326: canvas pixels are planar, not
    geographic — [400,350] would mean longitude 400° in WGS84. GeoJSON is CRS-agnostic at
    the API edge, so the wire stays `[[x,y],…]`: `ST_GeomFromGeoJSON` on write,
    `ST_AsGeoJSON` on read (`backend/src/geometry.rs` closes/parses rings). ⚠ Every write
    wraps `ST_SetSRID(ST_GeomFromGeoJSON(...), 0)` — bare `ST_GeomFromGeoJSON` stores
    SRID 4326 **silently** and every spatial predicate then fails. NULL = unset floor
    (replaces `'[]'`); GiST index `work_centers_shape_geom_idx`. All placement math is
    SQL: `ST_Covers` fits (wall-flush allowed), a 40px `generate_series` grid for free
    spots (row-major, the old frontend scan's order), `NOT EXISTS` overlap against the
    center's stations. New `GET /api/work-centers/{id}/free-spot?width&height` → `{x, y}`
    or 422 "No free spot fits inside the floor polygon". The frontend's bbox `findFreeSpot`
    is gone; POST/PUT validate placement server-side (422), so a dragged station can no
    longer pass through walls. Test DBs run `postgis/postgis:16-3.5`; deployment image
    `postgis/postgis:15-3.5`.
13. **Round 4.5 — stations are polygons too** (supersedes §3's `pos_x/pos_y/width/height`,
    §4's wire fields, §6's box node). `work_stations` drops the four pos/size columns for
    `shape geometry(Polygon, 0)` in **absolute canvas coordinates** — same SRID-0 rationale,
    same GeoJSON edge, same containment + `ST_Relate '2********'` overlap validation (area
    overlap true, edge-touch allowed). POST without `shape` auto-places a default 160×100
    rect at the first free spot; the wire carries an **open ring** both ways (GET strips
    ST_AsGeoJSON's closing point). Seed: d030 writes rectangular footprint rings; WC-WELD
    rows tightened to 160px tall — the old 170px rows left no 160×100 free spot anywhere on
    that floor. §5.2's station table is historical (pre-dates the round-3 regrid); d030's
    `STATIONS` const is the source of truth. Frontend: each station renders as an **SVG
    ring** sized to its bbox (U-shaped bays render U-shaped), dragging **translates the
    whole ring** (`translateRing`, vitest), the edit dialog and drawer drop width/height.
14. **No vertex editor** (scope, aligned with decision 8): round 4.5 is the storage model —
    default rect on create, ring translation on drag. Vertex-level shape editing stays out
    of scope until a UX round asks for it.
15. **Inventory lots test scoped to bin-controlled stock** (test fix, not a seed change):
    `test_seeded_lots_sum_to_the_aggregate` demanded aggregate `quantity > 0` for **every**
    lot, including the 31 equipment ledger rows whose aggregates the round-3 consumption
    zeroes (installed at stations). The loop now iterates the bin-controlled lots only; the
    equipment half stays proven by `seed_invariant_test` (ledger sum 1, aggregate 0).

## 1. Context (scouted 2026-12-17)

- `work_centers` table/model/service/API exist but are **read-only GETs**, minimal columns
  (`code/name/description/location/capacity/is_active`), and **unseeded**.
  `work_orders`/`manufacturing_orders`/`production_runs` already reference `work_centers(id)`.
- No `work_stations`, no routes, nothing spatial anywhere.
- Assets run `ASSET-001..086`; the only equipment-like assets are ASSET-055/056
  (Floor Control Station / Console — products, not shop equipment).
- Asset categories today: `part_design`, `order_serialization`, `production`
  (`frontend/src/constants/assetOptions.ts` + backend `models/assets.rs` mirror).
- `assets` already has `unit_cost DECIMAL(20,10)` (nullable, m20261206_007 wizard field) —
  equipment prices go there; no new cost table.
- `inventory_items.lot_number` was **dropped by m20261214_026** — lot identity now lives on
  cage lots (`inventory_lots.lot_number`); the ledger keeps `serial_number` +
  `supplier_lot_number`. Equipment gets serials + vendor batches, **not** lot numbers.
- House graph library: **React Flow (`@xyflow/react`)** — `CageLotMap.tsx` (floor-plan canvas,
  drag-persist, fitBounds) + `utils/cageLayout.ts` (pure layout math, vitest-tested) is the
  exact template.
- Routing: no react-router. `App.tsx` switches on the first path segment; `/cages/{id}` parses
  `seg[1]` in-page. `MODULE_SLUGS` only special-cases `bom↔boms` — `work-centers` resolves by
  identity; **no `api.ts` routing-table change needed**.
- Migration discipline: `m*` schema / `d*` data, registered in `backend/src/migration/mod.rs`
  (data migrations run last; **m026 stays registered last** — it drops
  `inventory_items.lot_number` after the seeds). Const arrays + `exec_raw_sql`; resolve rows by
  code (never hardcoded ids); idempotent; `down()` enumerates exactly what was inserted.
  Next numbers: **028** (schema), **029–031** (data). **No new PG ENUM types** (project memory:
  ENUM columns reject String/i32 in SeaORM 2.x — use VARCHAR/INTEGER/JSONB/BOOLEAN).
- d017 inventory invariant: every asset gets one `inventory` aggregate row (`uq_inventory_asset_id`);
  stocked assets' `inventory_items` lots sum exactly to on-hand. d020 pattern: purchased assets
  are seeded from a `(code, name, uom, vendor, cost, status, description)` tuple array.

## 2. Decisions

**User-confirmed (2026-12-17):**

1. **Furniture is drawn by the station** (kind: desk/bench/table/machine/stand/hood); only real
   equipment (CNC, welders, crane, test stands…) gets Asset records.
2. **v1 = full editing**: station create/edit/delete + drag-to-move with persisted positions,
   equipment assign/unassign, route management UI (create route, add/remove steps, connect
   steps, edit travel times/lead times, delete route).
3. **New `equipment` asset category** (backend category list + frontend `ASSET_CATEGORIES`) —
   *superseded 2026-12-18: equipment is a tag, see Amendment.*

**Judgment calls (override any at review):**

4. A route's subject is **`asset_id`** — the part being built is an Asset (the BOM/genealogy
   world; assets seed with `product_id NULL`, the products table is effectively unused) —
   *superseded 2026-12-18: routes are asset-free station graphs, see Amendment.*
5. Polygon = **JSONB column on `work_centers`**: array of integer `[x, y]` points in canvas px
   (same coordinate world as cage `pos_x/pos_y`), e.g. `[[0,0],[900,0],[900,400],[400,700]]` —
   *superseded 2026-12-18 rounds 4/4.5: `shape geometry(Polygon, 0)` on floors **and**
   stations, see Amendment.*
6. Canvas = **React Flow**, reusing the CageLotMap pattern (custom `nodeTypes`, pure layout
   util, `fitBounds` on mount, integer-snapped drag persistence).
7. Routes stored as **node/edge lists** (`route_steps` + `route_edges`), edited through one
   **graph-replace PUT**; acyclicity + station-existence validated in the service layer
   (Postgres can't express acyclicity; the seed is acyclic by construction and a test proves it).
8. Work-center **create/delete UI and polygon vertex editing are out of scope** (5 seeded
   centers; metadata + polygon editable via the extended PUT). Station code: globally UNIQUE,
   required on create (cages pattern).
9. Route-graph replace payloads reference steps by **0-based array index** (edges carry
   `from`/`to` indices into the `steps` array); the server inserts steps, maps indices → new
   step ids, then inserts edges. Avoids client/server id juggling on replace.
10. Equipment ledger rows get **`inventory_lot_id = NULL`** — equipment is installed at a
    work-station, not stored in a cage bin. If an existing seed test asserts every
    `inventory_items` row is bin-assigned, scope that test to the assets it covers (flag in
    the report; do not delete the assertion).

## 3. Schema — `backend/src/migration/m20261217_028_work_center_layout.rs`

Raw SQL via `exec_raw_sql` (house style), all nullable/defaulted so nothing breaks:

```sql
CREATE EXTENSION IF NOT EXISTS postgis;                            -- rounds 4/4.5

ALTER TABLE work_centers
  ADD COLUMN IF NOT EXISTS shape geometry(Polygon, 0);             -- canvas px, SRID 0 (planar); NULL = unset

CREATE INDEX IF NOT EXISTS work_centers_shape_geom_idx
  ON work_centers USING GiST (shape);

ALTER TABLE assets
  ADD COLUMN IF NOT EXISTS is_equipment BOOLEAN NOT NULL DEFAULT FALSE;  -- equipment is a tag (Amendment 2026-12-18)

CREATE TABLE IF NOT EXISTS work_stations (
  id SERIAL PRIMARY KEY,
  work_center_id INTEGER NOT NULL REFERENCES work_centers(id) ON DELETE CASCADE,
  code VARCHAR(50) NOT NULL UNIQUE,          -- 'WS-MACH-01' style
  name VARCHAR(255) NOT NULL,
  kind VARCHAR(50) NOT NULL DEFAULT 'bench', -- desk|bench|table|machine|stand|hood (VARCHAR, no ENUM)
  shape geometry(Polygon, 0),                -- footprint ring, absolute canvas px (round 4.5; was pos_x/pos_y/width/height)
  is_active BOOLEAN NOT NULL DEFAULT TRUE,
  created_at TIMESTAMP NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS work_station_assets (
  id SERIAL PRIMARY KEY,
  work_station_id INTEGER NOT NULL REFERENCES work_stations(id) ON DELETE CASCADE,
  asset_id INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
  pos_x INTEGER, pos_y INTEGER,              -- offset within station; NULL = auto-grid
  created_at TIMESTAMP NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
  UNIQUE (work_station_id, asset_id)
);

CREATE TABLE IF NOT EXISTS routes (
  id SERIAL PRIMARY KEY,
  code VARCHAR(50) NOT NULL UNIQUE,          -- 'RTE-001'
  name VARCHAR(255) NOT NULL,
  description TEXT,
  is_active BOOLEAN NOT NULL DEFAULT TRUE,
  created_at TIMESTAMP NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS route_steps (
  id SERIAL PRIMARY KEY,
  route_id INTEGER NOT NULL REFERENCES routes(id) ON DELETE CASCADE,
  work_station_id INTEGER NOT NULL REFERENCES work_stations(id) ON DELETE CASCADE,
  step_no INTEGER NOT NULL DEFAULT 0,        -- display-order hint, not a constraint
  lead_time_minutes INTEGER NOT NULL DEFAULT 0,  -- the "lead-time at each work-station"
  notes TEXT,
  created_at TIMESTAMP NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS route_edges (
  id SERIAL PRIMARY KEY,
  route_id INTEGER NOT NULL REFERENCES routes(id) ON DELETE CASCADE,
  from_step_id INTEGER NOT NULL REFERENCES route_steps(id) ON DELETE CASCADE,
  to_step_id INTEGER NOT NULL REFERENCES route_steps(id) ON DELETE CASCADE,
  travel_time_minutes INTEGER NOT NULL DEFAULT 0, -- trip cost (time)
  travel_cost NUMERIC(20,10),                      -- trip cost (money), nullable
  notes TEXT,
  created_at TIMESTAMP NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
  CHECK (from_step_id <> to_step_id)
);
```

`down()` drops the 4 tables + the shape and `is_equipment` columns. Register in `mod.rs`: **028 in the schema
block** (before the data migrations), **029–031 at the end of the data block** (m026 stays
last — 028 does not touch seeded tables, so schema-block placement is fine).

## 4. Backend layers (follow `work_centers`/`cages` house patterns)

- **Models** (`backend/src/models/`): `work_stations.rs`, `work_station_assets.rs`,
  `routes.rs`, `route_steps.rs`, `route_edges.rs` (DeriveEntityModel + relations: station
  has_many station_assets/route_steps + belongs_to work_center; route has_many
  steps/edges (no asset — Amendment 2026-12-18); step belongs_to route/station; edge belongs_to route +
  **two** belongs_to route_steps variants `FromStep`/`ToStep`). Extend `work_centers.rs`
  Model with `shape` — `#[sea_orm(ignore)] serde_json::Value`, populated by the service from
  `ST_AsGeoJSON` (sea-orm has no geometry type; rounds 4/4.5). Register all in `models/mod.rs`.
  ⚠ Ignoring `shape` breaks the `ActiveModel` literals in
  `backend/tests/services/work_centers_service_test.rs` — update them (compiler finds them).
- **Services** (`backend/src/services/`): `work_stations_service.rs` (CRUD + list by center +
  assign/unassign asset), `routes_service.rs` (CRUD + graph-replace with validation: every
  edge endpoint index in range, no self-loops, **no cycles** — DFS/Kahn check, every step's
  station exists; readable errors the API maps to 422). Doc-comment style of
  `work_centers_service.rs`.
- **API** (`backend/src/api/`, register in `api/mod.rs`; envelope `{status, message|data}`,
  `Ok(HttpResponse)` only, `unprocessable/not_found/server_error` helpers + `opt_str` — copy
  `api/cages.rs`; camelCase wire transforms per `api/assets.rs`):
  - `work_stations.rs`:
    - `GET /api/work-stations?work_center_id={id}` — each station carries its equipment via
      map-join: `[{id, workStationId, code, name, kind, description, shape, isActive,
      equipment: [{id, assetId, assetCode, name, posX, posY}]}]` (the equipment entry's `id`
      is the `work_station_assets` row id, needed for unassign; `shape` is the station's open
      ring `[[x,y],…]` — round 4.5; the equipment offsets `posX/posY` are unchanged).
    - `POST /api/work-stations` `{workCenterId, code, name, kind?, description?, shape?}` → 201;
      422 when code/name/workCenterId missing, code duplicates, or `shape` fails placement
      validation (≥3 integer points; ST_Covers inside the floor; no `ST_Relate '2********'`
      overlap). Omitted `shape` auto-places a default 160×100 rect on the first free grid spot.
    - `PUT /api/work-stations/{id}` — partial update (name/code/kind/description/shape/isActive);
      `shape` re-validates placement excluding the station itself (422 on failure).
    - `DELETE /api/work-stations/{id}`.
    - `POST /api/work-stations/{id}/assets` `{assetId, posX?, posY?}` → 201; 422 on unknown
      station/asset or duplicate pair (readable).
    - `DELETE /api/work-station-assets/{id}` (unassign).
  - `routes.rs`:
    - `GET /api/routes` — each route with **nested steps +
      edges**; steps enriched with station code/name (row-enrichment map join):
      `[{id, code, name, description, isActive,
      steps: [{id, stepNo, workStationId, stationCode, stationName, leadTimeMinutes, notes}],
      edges: [{id, fromStepId, toStepId, travelTimeMinutes, travelCost, notes}]}]`.
    - `GET /api/routes/{id}` — same shape, single.
    - `POST /api/routes` `{code, name, description?, steps?, edges?}` → 201 — one
      transaction, same graph-write path as PUT.
    - `PUT /api/routes/{id}` `{name?, description?, isActive?, steps?, edges?}` — replaces the
      graph atomically (validate first, then delete steps+edges, re-insert; one transaction).
      Steps payload: `[{workStationId, stepNo?, leadTimeMinutes?, notes?}]`; edges payload:
      `[{from, to, travelTimeMinutes?, travelCost?, notes?}]` where `from`/`to` are 0-based
      indices into `steps` (decision 9).
    - `DELETE /api/routes/{id}` — steps/edges cascade.
  - Extend `work_centers.rs` API: GET list/by-id payloads gain `shape` + `stationCount`
    (row-enrichment loop house pattern); add `PUT /api/work-centers/{id}`
    `{name?, description?, location?, capacity?, isActive?, shape?}`. Ring validation: when
    present, must be a JSON array of `[number, number]` pairs, else 422. Plus
    `GET /api/work-centers/{id}/free-spot?width&height` → `{x, y}` or 422 (round 4).
- **Category**: *superseded 2026-12-18* — no new category. `models/assets.rs` gains an
  `is_equipment` column (read-only on the wire: create/update ignore it — the seed decides)
  and `categories()` stays at 3; the frontend renders one teal `EQUIPMENT_TAG` bubble wherever
  category bubbles do.

## 5. Seed dataset

House discipline for all three: const arrays + `exec_raw_sql`, resolve by code, idempotent,
`down()` enumerates exactly what it inserted. Templates: d019/d020 (assets), d017/d021
(inventory), d008/d022 (WHERE NOT EXISTS / VALUES-join).

### 5.1 `d20261217_029_seed_equipment_assets.rs` — 31 equipment assets

Tuple shape mirrors d020's `PURCHASED_ASSETS`: `(code, name, uom, vendor, cost, status, description)`.
All: `category='production'`, `is_equipment=TRUE`, `procurement_type='buy'`, UOM `EA`, status
`completed` (Amendment 2026-12-18), `unit_cost` set. Vendors resolved **by name** (COALESCE pattern —
both exist: `Atlas Industrial` d001, `McMaster-Carr` d008).

| Code | Name | Vendor | unit_cost | Station |
|---|---|---|---:|---|
| ASSET-087 | CNC Vertical Milling Center | Atlas Industrial | 145000.00 | WS-MACH-01 |
| ASSET-088 | CNC Turning Center | Atlas Industrial | 168000.00 | WS-MACH-02 |
| ASSET-089 | Manual Knee Mill | Atlas Industrial | 22500.00 | WS-MACH-03 |
| ASSET-090 | Coordinate Measuring Machine | Atlas Industrial | 96000.00 | WS-MACH-05 |
| ASSET-091 | Surface Plate & Inspection Set | McMaster-Carr | 3800.00 | WS-MACH-05 |
| ASSET-092 | Parts Wash Station | McMaster-Carr | 5200.00 | WS-MACH-04 |
| ASSET-093 | Bench Grinder (Deburr) | McMaster-Carr | 1450.00 | WS-MACH-04 |
| ASSET-094 | TIG Welder 250A | McMaster-Carr | 8500.00 | WS-WELD-01 |
| ASSET-095 | MIG Welder 350A | McMaster-Carr | 6900.00 | WS-WELD-02 |
| ASSET-096 | Welding Positioner | Atlas Industrial | 18400.00 | WS-WELD-02 |
| ASSET-097 | Fume Extraction Unit | McMaster-Carr | 4300.00 | WS-WELD-01 |
| ASSET-098 | Belt Sander / Finish Grinder | McMaster-Carr | 3600.00 | WS-WELD-05 |
| ASSET-099 | Weld Fixture Table | Atlas Industrial | 7800.00 | WS-WELD-04 |
| ASSET-100 | Autoclave Cure Vessel | Atlas Industrial | 210000.00 | WS-COMP-04 |
| ASSET-101 | Vacuum Infusion Pump Set | McMaster-Carr | 12500.00 | WS-COMP-03 |
| ASSET-102 | Cure Oven | Atlas Industrial | 38000.00 | WS-COMP-05 |
| ASSET-103 | Trim Router Bench | McMaster-Carr | 5600.00 | WS-COMP-06 |
| ASSET-104 | Vacuum Bagging Kit | McMaster-Carr | 2800.00 | WS-COMP-01 |
| ASSET-105 | 5t Hoist Crane | Atlas Industrial | 32000.00 | WS-ASSY-05 |
| ASSET-106 | Digital Torque Wrench Set | McMaster-Carr | 4700.00 | WS-ASSY-04 |
| ASSET-107 | Hydraulic Jack Set 20t | Atlas Industrial | 11500.00 | WS-ASSY-07 |
| ASSET-108 | Engine Assembly Rotating Stand | Atlas Industrial | 26500.00 | WS-ASSY-01 |
| ASSET-109 | Clean Bench Workcell | McMaster-Carr | 8800.00 | WS-ASSY-06 |
| ASSET-110 | Thrust Structure Test Jig | Atlas Industrial | 15300.00 | WS-ASSY-02 |
| ASSET-111 | Gimbal Actuator Test Set | Atlas Industrial | 19800.00 | WS-ASSY-03 |
| ASSET-112 | DAQ Acquisition System | McMaster-Carr | 24000.00 | WS-TEST-01 |
| ASSET-113 | Ultrasonic NDT Flaw Detector | McMaster-Carr | 17600.00 | WS-TEST-04 |
| ASSET-114 | Avionics Tester | McMaster-Carr | 21500.00 | WS-TEST-05 |
| ASSET-115 | Load Cell Test Rig 5k lbf | Atlas Industrial | 34000.00 | WS-TEST-01 |
| ASSET-116 | Environmental Test Chamber | Atlas Industrial | 88000.00 | WS-TEST-07 |
| ASSET-117 | Precision Bench Scale | McMaster-Carr | 6400.00 | WS-TEST-06 |

Insert guards: assets `WHERE NOT EXISTS` by `asset_code` (asset_code has no unique constraint);
`inventory` row per asset `(asset_id, quantity=1, quantity_allocated=0)` with
`ON CONFLICT DO NOTHING` (`uq_inventory_asset_id`); one `inventory_items` row per asset:
`quantity=1`, `quantity_allocated=0`, `serial_number='EQP-<code digits>-S1'` (e.g.
`EQP-087-S1`; the partial unique index on serial makes this the idempotency guard —
`WHERE NOT EXISTS` on it), `supplier_lot_number` vendor batch (Atlas → `ATL-EQP-22xx`,
McMaster → `MC-EQP-33xx`, sequential), `manufacture_date = NOW() - INTERVAL '<n> days'`
(staggered ages), `license_plate_number NULL`, `inventory_lot_id NULL` (decision 10),
`expiration_date NULL`, `parent_work_order_id NULL`.

`down()`: delete inventory_items by serial range, inventory + assets by
`asset_code IN ('ASSET-087'…'ASSET-117')`.

### 5.2 `d20261217_030_seed_work_centers.rs` — 5 centers, 32 stations, 31 assignments

Centers (`WHERE NOT EXISTS` by code — the table has **no unique constraint**):

| Code | Name | Location | Capacity | Shape ring (canvas px) |
|---|---|---|---:|---|
| WC-MACH | Machining & Structures | Building 1 — South Shop | 10 | `[[0,0],[1000,0],[1000,350],[450,350],[450,700],[0,700]]` (L) |
| WC-WELD | Welding & Metal Fab | Building 1 — North Shop | 8 | `[[0,0],[900,0],[900,550],[0,550]]` (rectangle) |
| WC-COMP | Composite Layup & Cure | Building 2 — East Wing | 6 | `[[0,0],[250,0],[250,400],[650,400],[650,0],[900,0],[900,700],[0,700]]` (U, opens up) |
| WC-ASSY | Engine & Stage Assembly | Building 2 — Clean Bay | 12 | `[[0,0],[1000,0],[1000,300],[650,300],[650,750],[350,750],[350,300],[0,300]]` (T) |
| WC-TEST | Test & QA | Building 3 — Test Cell | 9 | `[[200,0],[600,0],[800,350],[600,700],[200,700],[0,350]]` (hexagon) |

Descriptions: one line each, e.g. WC-MACH "CNC milling, turning, CMM inspection and deburr
for structural parts". `is_active = TRUE`.

Stations — **historical**: round 4.5 seeds rectangular footprint **rings** into
`work_stations.shape` (absolute canvas px) instead of `pos_x/pos_y/width/height`, and the
table below predates the round-3 regrid — d030's `STATIONS` const is the source of truth.
Original columns `(center code, code, name, kind, pos_x, pos_y, width, height)`, hand-placed
inside each polygon (canvas px, top-left origin):

| Station | Kind | x | y | w | h | Equipment |
|---|---|---:|---:|---:|---:|---|
| WS-MACH-01 CNC Mill Bay | machine | 40 | 40 | 220 | 160 | ASSET-087 |
| WS-MACH-02 CNC Lathe Bay | machine | 300 | 40 | 220 | 160 | ASSET-088 |
| WS-MACH-03 Manual Mill Station | machine | 560 | 40 | 180 | 140 | ASSET-089 |
| WS-MACH-04 Deburr & Wash Bench | bench | 780 | 40 | 180 | 100 | ASSET-092, 093 |
| WS-MACH-05 CMM Inspection Desk | desk | 40 | 420 | 160 | 100 | ASSET-090, 091 |
| WS-MACH-06 Stock Staging | table | 240 | 560 | 200 | 120 | — |
| WS-WELD-01 Weld Cell 1 | machine | 40 | 40 | 200 | 150 | ASSET-094, 097 |
| WS-WELD-02 Weld Cell 2 | machine | 280 | 40 | 200 | 150 | ASSET-095, 096 |
| WS-WELD-03 Weld Table | table | 520 | 40 | 200 | 120 | — |
| WS-WELD-04 Fixture Bench | bench | 720 | 40 | 160 | 100 | ASSET-099 |
| WS-WELD-05 Grinding Bay | bench | 40 | 260 | 160 | 100 | ASSET-098 |
| WS-WELD-06 Fume Hood Station | hood | 260 | 260 | 160 | 110 | — |
| WS-COMP-01 Layup Table 1 | table | 20 | 40 | 200 | 120 | ASSET-104 |
| WS-COMP-02 Layup Table 2 | table | 20 | 200 | 200 | 120 | — |
| WS-COMP-03 Vacuum Infusion Bench | bench | 660 | 40 | 200 | 110 | ASSET-101 |
| WS-COMP-04 Autoclave Area | machine | 660 | 200 | 220 | 160 | ASSET-100 |
| WS-COMP-05 Cure Oven | machine | 300 | 450 | 200 | 150 | — |
| WS-COMP-06 Trim Bay | bench | 550 | 450 | 180 | 100 | ASSET-103 |
| WS-ASSY-01 Engine Assembly Stand | stand | 40 | 40 | 220 | 160 | ASSET-108 |
| WS-ASSY-02 Thrust Structure Jig | stand | 300 | 40 | 200 | 150 | ASSET-110 |
| WS-ASSY-03 Gimbal Test Position | stand | 540 | 40 | 180 | 140 | ASSET-111 |
| WS-ASSY-04 Torque Station | bench | 780 | 40 | 160 | 100 | ASSET-106 |
| WS-ASSY-05 Hoist/Crane Bay | machine | 380 | 330 | 220 | 160 | ASSET-105 |
| WS-ASSY-06 Clean Bench | bench | 380 | 510 | 160 | 100 | ASSET-109 |
| WS-ASSY-07 Stage Mate Table | table | 390 | 630 | 200 | 120 | — |
| WS-TEST-01 Engine Test Stand 1 | stand | 250 | 60 | 200 | 150 | ASSET-115, 112 |
| WS-TEST-02 Engine Test Stand 2 | stand | 250 | 260 | 200 | 150 | — |
| WS-TEST-03 Structural Test Rig | stand | 140 | 430 | 180 | 140 | — |
| WS-TEST-04 NDT Bench | bench | 390 | 420 | 160 | 100 | ASSET-113 |
| WS-TEST-05 Avionics Test Bench | bench | 560 | 250 | 160 | 100 | ASSET-114 |
| WS-TEST-06 Weigh Station | desk | 250 | 600 | 150 | 100 | ASSET-117 |
| WS-TEST-07 Environmental Soak Bay | machine | 420 | 540 | 180 | 140 | ASSET-116 |

Stations insert `ON CONFLICT (code) DO NOTHING` (code is UNIQUE); assignments via
`(station code, asset code)` VALUES-join `ON CONFLICT DO NOTHING` (UNIQUE pair). Offsets
`pos_x/pos_y` NULL → frontend auto-grids chips inside the station.

`down()`: work_station_assets by (station code, asset code) pairs; stations by code;
centers by code.

### 5.3 `d20261217_031_seed_routes.rs` — 7 routes (asset-free since the Amendment)

Routes (`ON CONFLICT (code) DO NOTHING`; **no asset link** — the Part column below records
what each route's *name* describes, nothing more); steps resolved by `(route code, station code)` —
**within a route each station appears at most once**, so edges can also be resolved by
`(route code, from-station code, to-station code)` via VALUES-join (no temp keys needed).
Step guard: `WHERE NOT EXISTS` on `(route_id, work_station_id)`; edge guard: `WHERE NOT
EXISTS` on the same triple.

| Code | Name | Part | Centers | Shape |
|---|---|---|---|---|
| RTE-001 | Hinge bracket weld-up | ASSET-050 Fairing Hinge Bracket | WC-WELD | linear (3) |
| RTE-002 | First-stage engine assembly | ASSET-059 First-Stage Engine | WC-ASSY | **branch+merge** (4) |
| RTE-003 | Stringer layup & cure | ASSET-052 Interstage Stringer | WC-COMP | linear (4) |
| RTE-004 | Engine frame machining | ASSET-060 Engine Frame / Thrust Structure | WC-MACH | **branch+merge** (4) |
| RTE-005 | Avionics bay install | ASSET-053 Stage Avionics Bay | WC-ASSY → WC-TEST | linear, **cross-center** (3) |
| RTE-006 | Engine test readiness | ASSET-059 First-Stage Engine | WC-TEST | linear (4) |
| RTE-007 | Chamber & nozzle weld | ASSET-061 Combustion Chamber | WC-WELD | linear (3) |

ASSET-059 is the subject of two routes (RTE-002, RTE-006) — the "multiple routings per part"
case, now expressed by name only.
Part names verified against d015/d019/d020.

**Steps** `(route, step_no, station, lead_time_minutes, notes)`:

| Route | # | Station | Lead | Notes |
|---|---|---|---:|---|
| RTE-001 | 1 | WS-WELD-04 Fixture Bench | 45 | Clamp & align bracket to fixture |
| RTE-001 | 2 | WS-WELD-01 Weld Cell 1 | 90 | TIG weld hinge lugs |
| RTE-001 | 3 | WS-WELD-05 Grinding Bay | 30 | Grind weld, blend & inspect |
| RTE-002 | 1 | WS-ASSY-01 Engine Assembly Stand | 240 | Mount frame & thrust structure |
| RTE-002 | 2 | WS-ASSY-06 Clean Bench | 60 | Injector & plumbing prep (ESD bench) |
| RTE-002 | 3 | WS-ASSY-03 Gimbal Test Position | 90 | Gimbal actuator function check |
| RTE-002 | 4 | WS-ASSY-05 Hoist/Crane Bay | 120 | Hoist engine into stage-mate position |
| RTE-003 | 1 | WS-COMP-01 Layup Table 1 | 120 | Dry layup & bagging |
| RTE-003 | 2 | WS-COMP-03 Vacuum Infusion Bench | 90 | Infusion resin feed |
| RTE-003 | 3 | WS-COMP-04 Autoclave Area | 240 | Cure cycle |
| RTE-003 | 4 | WS-COMP-06 Trim Bay | 45 | Trim & bond |
| RTE-004 | 1 | WS-MACH-01 CNC Mill Bay | 180 | Mill pockets & mounting faces |
| RTE-004 | 2 | WS-MACH-02 CNC Lathe Bay | 120 | Turn thrust-path bosses |
| RTE-004 | 3 | WS-MACH-05 CMM Inspection Desk | 60 | CMM inspection vs model |
| RTE-004 | 4 | WS-MACH-04 Deburr & Wash Bench | 30 | Deburr, wash, dry |
| RTE-005 | 1 | WS-ASSY-06 Clean Bench | 60 | Bench integration & harness dress |
| RTE-005 | 2 | WS-TEST-05 Avionics Test Bench | 90 | Power-on & functional test |
| RTE-005 | 3 | WS-TEST-06 Weigh Station | 15 | Record as-installed mass |
| RTE-006 | 1 | WS-TEST-01 Engine Test Stand 1 | 120 | Install engine, hook up plumbing |
| RTE-006 | 2 | WS-TEST-06 Weigh Station | 20 | Tare & balance check |
| RTE-006 | 3 | WS-TEST-07 Environmental Soak Bay | 180 | Conditioned soak run |
| RTE-006 | 4 | WS-TEST-02 Engine Test Stand 2 | 240 | Certification run (stand 2) |
| RTE-007 | 1 | WS-WELD-03 Weld Table | 60 | Fit-up chamber liner to cooling jacket |
| RTE-007 | 2 | WS-WELD-02 Weld Cell 2 | 150 | Positioner weld, regen channels |
| RTE-007 | 3 | WS-WELD-05 Grinding Bay | 40 | Grind weld crowns & blend |

**Edges** `(route, from-station, to-station, travel_time_minutes, travel_cost)`:

| Route | From → To | Travel min | Cost |
|---|---|---:|---:|
| RTE-001 | WS-WELD-04 → WS-WELD-01 | 3 | 0.00 |
| RTE-001 | WS-WELD-01 → WS-WELD-05 | 4 | 0.00 |
| RTE-002 | WS-ASSY-01 → WS-ASSY-05 | 5 | 12.00 |
| RTE-002 | WS-ASSY-06 → WS-ASSY-05 | 4 | 0.00 |
| RTE-002 | WS-ASSY-03 → WS-ASSY-05 | 3 | 0.00 |
| RTE-003 | WS-COMP-01 → WS-COMP-03 | 2 | 0.00 |
| RTE-003 | WS-COMP-03 → WS-COMP-04 | 6 | 25.00 |
| RTE-003 | WS-COMP-04 → WS-COMP-06 | 5 | 0.00 |
| RTE-004 | WS-MACH-01 → WS-MACH-05 | 4 | 2.50 |
| RTE-004 | WS-MACH-02 → WS-MACH-05 | 5 | 2.50 |
| RTE-004 | WS-MACH-05 → WS-MACH-04 | 3 | 0.00 |
| RTE-005 | WS-ASSY-06 → WS-TEST-05 | 12 | 8.00 |
| RTE-005 | WS-TEST-05 → WS-TEST-06 | 3 | 0.00 |
| RTE-006 | WS-TEST-01 → WS-TEST-06 | 4 | 0.00 |
| RTE-006 | WS-TEST-06 → WS-TEST-07 | 8 | 15.00 |
| RTE-006 | WS-TEST-07 → WS-TEST-02 | 6 | 10.00 |
| RTE-007 | WS-WELD-03 → WS-WELD-02 | 3 | 0.00 |
| RTE-007 | WS-WELD-02 → WS-WELD-05 | 4 | 0.00 |

RTE-002 and RTE-004 are the branch+merge DAGs (three edges into the merge step); RTE-005
crosses centers (the 12-min edge is the cart trip WC-ASSY → WC-TEST).

`down()`: route_edges + route_steps by route code, routes by code.

### 5.4 Seed invariants (proven by tests, §7)

- 5 centers, each floor `shape` ≥ 3 points; every station's `shape` is **ST_Covers-contained**
  by its center's floor (rounds 4/4.5 — placement proven in SQL); ≥ 5 stations per center
  (6/6/6/7/7 = 32).
- Every equipment asset (31) has exactly one `inventory` row (qty 1) and one
  `inventory_items` row (qty 1) whose serial is set and unique.
- Every route step's station exists; every seeded route passes a topological-sort
  acyclicity check; RTE-002/RTE-004 have a step with in-degree ≥ 2 (the merge).
- `quantity_allocated` 0 everywhere; `inventory_lot_id` NULL for equipment (decision 10).

## 6. Frontend

- **Types** (`frontend/src/types/index.ts`): `WorkCenter` (`shape: number[][]` open ring,
  `stationCount?`), `WorkStation` (incl. `description?`, `shape` — round 4.5 replaced
  `posX/posY/width/height`), `WorkStationAsset` (camelCase wire shape per §4; its `posX/posY`
  equipment offsets unchanged). Route types removed with the routes layer (Amendment 2026-12-18 round 2).
- **`services/api.ts`**: clients `workCenters` (`getAll/getById/update` + `getFreeSpot` —
  round 4), `workStations` (`getByCenter/create/update/remove/assignAsset/unassignAsset`;
  create/update carry `description` + `shape`). The `routes` client is gone (Amendment 2026-12-18 round 2).
  **No routing-table change** (identity).
- **`components/layout/Sidebar.tsx`**: third nested button in the `production-runs` fragment —
  "Work Centers" (lucide `Map`), `goTo('work-centers')`, active on `activeModule ===
  'work-centers'` (covers list + detail sub-path). Update the fragment comment.
- **`App.tsx`**: `import WorkCenters from './pages/WorkCenters';` + `case 'work-centers':`.
- **`pages/WorkCenters.tsx`** — one page, three modes (Cages.tsx pattern: parse the sub-path,
  subscribe to `moduleNavigator`):
  - **List** (`/work-centers`): house table — code, name, location, station count, capacity,
    active; row click → `moduleNavigator.navigateTo('/work-centers/{id}')`.
  - **Detail** (`/work-centers/{id}`): Assets/BOM-convention header (plain back link, h2
    `Work Centers | {code} {name}` with violet pipe, Edit dialog, primary "+ New Station"),
    then the full-width canvas. Station details open in a **side-window drawer** (AssetBoard
    pattern) with labeled Name:/Description: rows + equipment assign/unassign.
  - **Add station**: inline violet create card on the canvas (Cages pattern —
    code/name/kind), placed at a **PostGIS free spot** (round 4 — the frontend bbox scan is
    gone; the card probes `getFreeSpot` for the real 160×100 station size and commits exactly
    that rect as an open ring); created stations default to 160×100 (round 3 — was a
    `/boms/new`-style page).
- **`utils/workCenterLayout.ts`** (pure + vitest, smaller than cageLayout since stations carry
  seeded positions): `normalizePolygon(polygon) → { points, width, height }` — translate so
  min-x/min-y = 0, compute bbox; empty/invalid polygon → zeros. `translateRing(ring, dx, dy)`
  (round 4.5) shifts an open ring whole — drag persistence. Equipment chips auto-grid
  inside a station via CSS flex-wrap (no math needed).
- **`components/WorkCenterMap.tsx`** (template: `CageLotMap.tsx`): module-scope
  `nodeTypes = { room, station }` — room node renders the SVG polygon (floor fill, `#3f3f46`
  walls, code+name label, sized to bbox); station node renders its **shape as an SVG ring**
  filling a bbox-sized node (round 4.5 — U-shaped bays render U-shaped) with kind icon
  (lucide), name, equipment chips (asset code + name). Selected station gets a violet stroke
  (`#8b5cf6`, width 3 vs 2); `fitBounds` on mount with **24px** padding (visible gap around the walls);
  SNAP_GRID `[1,1]`; dark-violet palette (panels `#1c1c1f`, borders `#27272a`/`#3f3f46`,
  violet-400 accent).
- **Interactions (full editing)**:
  - Click station → drawer: labeled Name:/Description:/Kind rows, equipment list with
    **assign** (SearchSelect over `isEquipment === true` assets **with stock on hand** — the
    house picker; round 3) /
    **unassign**, edit station (dialog: code/name/kind/description — width/height gone,
    round 4.5) and delete (`useDialog` ConfirmVariant).
  - Drag station → `onPositionChange` → PUT the whole translated `shape` ring (integer-snapped;
    422 → error + refetch, which snaps the node back to its stored polygon — rounds 4/4.5).
  - Click the floor — room node or pane — or the drawer backdrop closes the drawer
    (Amendment 2026-12-18).

## 7. Tests

Backend (rstest + testcontainers; migrations run in every test DB, so seeds are proven
end-to-end by `cargo test`). *(Round 2 ripped out the routes layer — `routes_service_test.rs`
and the routes-endpoint items below are historical.)*

- New `tests/services/work_stations_service_test.rs` + `tests/services/routes_service_test.rs`:
  CRUD, assign/unassign, graph-replace **rejects cycles** (e.g. A→B→A) and unknown stations
  and out-of-range edge indices, with readable errors; happy-path branch+merge graph.
- Placement tests (rounds 4/4.5): free-spot endpoint returns an inside spot for all 5
  centers; POST without shape lands inside; notch/overlap positions → 422; PUT drag outside
  → 422, inside → 200; a U-shaped ring round-trips through the geometry column
  (`test_station_placement_enforced`, `test_shape_round_trip`).
- Seed-invariant test (new file or extend `work_centers_service_test.rs`): §5.4's list —
  5 centers with non-empty `shape` polygons, every station ST_Covers-contained; ≥5 stations each; every route step's station exists;
  every seeded route topologically sortable; equipment assets: inventory row + lot sum = 1,
  aggregate quantity **0** while installed (round-3 consumption); merge steps exist (in-degree
  ≥ 2) in RTE-002/RTE-004.
- API tests (cages_api_test pattern): work-stations + routes endpoints — 200/201/404/422 with
  readable messages; assign 422s when the equipment has no stock on hand (round 3).
- Update `work_centers_service_test.rs` ActiveModel literals — `shape` is `#[sea_orm(ignore)]`,
  so the literals simply drop the field (rounds 4/4.5).

Frontend: vitest for `workCenterLayout.ts` (`normalizePolygon`: translate-to-origin, bbox,
empty → zeros, already-at-origin unchanged; `translateRing`: moves every point keeping the
ring open, negative deltas, empty stays empty) — mirrors the cageLayout tests. `npm run build`
typechecks. **No `npm run lint`** (never configured — project memory).

## 8. Verification

All cargo/npm in the devcontainer, `sh -c` form (project memory `devcontainer-exec-syntax`):

```bash
docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo check && cargo test"
docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo run --bin migrate up"
docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm run build"
```

- psql spot-checks on a fresh DB: `\d work_stations` etc.; counts match §5 tables
  (31 equipment, 5 centers, 32 stations, 31 assignments; routes counts historical — layer
  removed round 2); `shape geometry(Polygon, 0)` on work_centers + work_stations with the
  ST_Covers invariant at 0 violations; `curl /api/work-centers`, `/api/work-stations?work_center_id=1`
  return the seeded shapes. (Optional: throwaway-postgis live-API
  recipe — project memory `live-api-verification-throwaway-db`.)
- **Manual UI pass** (user): `/work-centers` list → click WC-MACH → L-shaped plan with
  stations + equipment chips; pick RTE-004 in the route picker → branch/merge DAG with travel
  labels; click the floor → selection clears;
  rename/move a station (drag translates the whole polygon) → reload → persists; assign + unassign equipment; create a
  route, add steps, connect, save, reload; delete flows with confirm dialogs; sidebar entry
  under Production opens the list; deep link `/work-centers/2` + browser Back/forward resolve.
- After every edit batch: reindex Qdrant (CLAUDE.md):
  `docker compose -f /Users/shuvo/projects/claude-code-indexer/docker-compose.yml up -d --force-recreate qdrant-indexer && docker wait qdrant-code-indexer`
  (gate hooks require a qdrant-find before Read; new files appear only after reindex).

## 9. Open items — user-confirmed vs. judgment calls

**User-confirmed:** §2 decisions 1–3, and the full-editing v1 scope.

**Judgment calls inside the approved plan** (flagged, not objected to — revisit only if the
user raises them): decisions 5–10 (JSONB polygon; React Flow;
graph-replace PUT + index-based edges; no work-center create/delete UI; equipment
`inventory_lot_id` NULL; serial/vendor-batch instead of lot numbers post-m026) —
decision 4 (route subject = asset_id) was reversed by the 2026-12-18 Amendment, and
decision 5 (JSONB polygon) by rounds 4/4.5 (`shape geometry(Polygon, 0)` on floors and
stations).

## 10. Follow-up / deferred work (cut or out of scope — not forgotten)

- Route **optimization** (Dijkstra/A* over steps+edges with lead times and trip costs) —
  ERP future; the schema captures everything needed now.
- Work-center create/delete UI; polygon **vertex** editing for floors **and** stations
  (round 4.5 is storage-only: default rect on create, whole-ring translation on drag —
  Amendment item 14; metadata + shape payload editable via PUT).
- Dragging equipment chips to arbitrary offsets (auto-grid; assign/unassign via panel).
- Work-order ↔ route integration (`work_orders.work_center_id` already exists; consuming
  routes is ERP work). Shift/role tracking, station capacity utilization, multi-center
  route animation.

## 11. Environment gotchas

- cargo/npm **only** in the devcontainer: `docker exec crucible-dev-container sh -c "cd
  /workspace/backend && …"` (CLAUDE.md's `docker exec -c` form is broken — project memory
  `devcontainer-exec-syntax`).
- `npm run lint` has never worked (no ESLint config) — never run it.
- Workflow implementer subagents died instantly (0 tokens) on 2026-12-12 — smoke-test one
  trivial agent before fanning out; inline fallback if dead.
- Gate hooks block Read/Bash until a `mcp__qdrant__qdrant-find` has been queried this
  session; new files are only searchable after reindex.
- No git commits unless the user asks.