# Equipment registry — a physical-machine instance model

Spec date: 2026-12-24 · Branch: `fix/separate-equipment-model`

## Context

The request: *"lets make a separate model called Equipment, similar to the Tools
model. This equipment model will have multiple instances to a single Asset
equipment. So lets rewire the backend and the frontend to pull from the new CRUD
endpoints for Equipment."*

Two findings from recon shape the design.

**1. Tools already *is* the "many instances → one asset" pattern.**
`backend/src/models/tools.rs` carries `asset_id INTEGER NOT NULL REFERENCES
assets(id)`, one row per *physical* tool, a server-generated serial number, and
the asset row acts as the tool *type* whose name the instance inherits.
`2026-12-20-round-3c-touch-ups-design.md` records that a separate `tool_types`
table was explicitly rejected for exactly this reason ("the Assets model already
is a typed, linkable registry"). The Equipment schema is therefore a copy of a
proven shape, not a new idea.

**2. "Equipment" already names two things**, and the new model lands on both:

- `assets.is_equipment` — a boolean tag on 31 seeded assets (ASSET-087 "CNC
  Vertical Milling Center" … ASSET-117, all `category='production'`), written
  only by `d20261217_029_seed_equipment_assets.rs`.
- `work_station_assets` — the table behind the WorkCenters station drawer's
  "Equipment" section and its "Assign equipment…" picker.

There is no `equipment` table today.

**Intended outcome:** one registry of physical machines, one meaning of the word
"equipment" in the UI, and no change to the shipped Tools feature.

## Goals

- A new `equipment` table: one row per physical machine *instance*, FK to an
  `is_equipment` asset, generated serial, nullable placement.
- Full CRUD at `/api/equipment`.
- An Equipment page that lists instances and opens a detail drawer.
- The WorkCenters station drawer's "Assign equipment…" picker reading from the
  new endpoint, so "equipment" means one thing in the UI.
- Users able to register a machine *type* that is not one of the 31 seeded ones.

## Non-goals

- Any change to the Tools resource, its page, its three consumers, or
  `utils/workInstructionRouting.ts`.
- Per-instance inventory (each equipment row carrying its own stock) — a new
  inventory model, not a column.
- Editing cabinet geometry, or any work-station layout change.
- Replacing Tools. Equipment is parallel, not a rename.

## Decisions

Made by the user:

1. **Equipment is parallel to Tools, not a replacement.** Equipment = big fixed
   machinery that lives at a work center/station. Tools stay exactly as they
   are — no renames, no consumer rewrites.
2. **Placement lives on new nullable columns** on the equipment table:
   `work_center_id` + `work_station_id`, both `ON DELETE SET NULL` — the tools
   shape. Not a reuse of `work_station_assets`.
3. **"Rewire" includes repointing the WorkCenters station drawer's "Assign
   equipment…" picker** onto `/api/equipment`.
4. **"CRUD" is literal** — GET list, GET by id, POST, PUT, DELETE.
5. ~~The "installed equipment is consumed stock" rule~~ — **RETRACTED by the
   user on review.** Equipment mirrors Tools exactly: many physical instances per
   machine type, no cap of any kind, and placing one moves no stock. The
   decrement, the zero-stock 422 and the "only one instance per asset"
   consequence are gone from the API, the seed and the tests.
6. **The Assets API accepts `is_equipment`.** Users can register a machine type
   that is not one of the 31 seeded ones, then add instances of it.

Made by the builder (correctable):

7. **`work_station_assets` is deleted.** Its stock coupling is *not* ported —
   with decision 5 retracted there is nothing to port. See "Verification
   correction".
8. **Wire casing is snake_case** (`asset_id`, `work_station_id`, `asset_name`),
   matching `tools`/`vendors`/`inventory`. camelCase is confined to the
   2026-12-17 work-centers cluster; Equipment is a new resource in the tools
   lineage.
9. **PUT is merge** (absent key keeps the stored value), per
   `work_stations.rs:254-256` — but the two placement columns test
   `data.get(k).is_some()` so an explicit `null` clears them. `vendors.rs`'s
   replace-with-`unwrap_or("")` silently blanks unset fields.
10. **POST requires an existing `asset_id`**; it does not find-or-create by name
    the way `tools_service::create_tool` does. Find-or-create would mint assets
    the Assets board cannot flag, and needs a UOM lookup.
11. **`pos_x` / `pos_y` are carried over** onto the equipment table, as they
    exist on `work_station_assets`. Nothing renders them: the map positions a
    station by its ring, and the drawer's Position field was dropped on review —
    the Location link is the way in. The columns stay; the UI does not show them.
12. **Seed plants 43 placed + 6 unplaced instances.** Twelve machine types carry
    a second instance and six of those span two work centers, which is the case
    the page's accordion exists to show.

## Verification correction

A recon sub-agent asserted `work_station_assets` was "equipment-only — every
writer and reader gated on `assets.is_equipment`". **That is wrong.** Verified
against the source:

- `backend/src/api/work_stations.rs:61-88` — `station_json` filters assignments
  only by `work_station_id == station.id` and emits **every** row as `equipment`.
  There is no `is_equipment` filter.
- `backend/src/api/work_stations.rs:391-393` — the assign handler gates only the
  *stock* side effect: `let stock = if asset.is_equipment { … } else { None };`.
  A non-equipment asset assigns fine, with no stock effect.

So the table is a **general asset-at-station** table that the UI happens to use
only for equipment. Deleting it removes a capability the API exposes today even
though no caller uses it. That is acceptable only because decision 3 repoints the
one caller.

**Resolved during implementation.** The sweep ran across models, services, api,
migrations, tests and the frontend. The only writers were
`POST`/`DELETE /api/work-station-assets/{…}`; the only reader was `station_json`'s
`equipment` array; the only caller of either endpoint was the WorkCenters station
drawer's picker, which decision 3 repoints. Nothing non-equipment depended on the
table, so it is deleted — the fallback (keep it, add an `equipment_id` column)
was not needed.

## Schema

`backend/src/migration/m20261224_040_create_equipment.rs`, following the
`m20261220_036_create_tools.rs` idiom (`exec_raw_sql`, sequence, column DEFAULT):

```sql
CREATE SEQUENCE IF NOT EXISTS equipment_serial_seq;

CREATE TABLE IF NOT EXISTS equipment (
  id SERIAL PRIMARY KEY,
  asset_id INTEGER NOT NULL REFERENCES assets(id) ON DELETE RESTRICT,
  serial_number VARCHAR(64) NOT NULL UNIQUE
    DEFAULT ('EQ-' || lpad(nextval('equipment_serial_seq')::text, 4, '0')),
  description TEXT,
  work_center_id  INTEGER REFERENCES work_centers(id)   ON DELETE SET NULL,
  work_station_id INTEGER REFERENCES work_stations(id)  ON DELETE SET NULL,
  pos_x DOUBLE PRECISION,
  pos_y DOUBLE PRECISION,
  created_at TIMESTAMP NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS equipment_center_idx  ON equipment(work_center_id);
CREATE INDEX IF NOT EXISTS equipment_station_idx ON equipment(work_station_id);

DROP TABLE IF EXISTS work_station_assets;   -- see Verification correction
```

`down()` drops `equipment` and the sequence. It does **not** rebuild
`work_station_assets` — its rows came from `d030`, which no longer plants them.

Migration numbers: highest schema is `m20261220_038`, highest data is
`d20261220_039`. **Next free: 040 (schema), 041 (data).**

Register in `backend/src/migration/mod.rs` at two points: `m20261224_040` in the
schema block after `m20261220_038`; `d20261224_041` in the data block after
`d20261220_037` and **before** `m20261214_026` (it resolves against d030's
stations and d029's assets, so it must run after both).

Also edit in place, per house convention (the demo DB is destroyed on redeploy):

- `m20261217_028_work_center_layout.rs` — delete the `work_station_assets`
  CREATE TABLE block.
- `d20261217_030_seed_work_centers.rs` — delete §3 (the assignment insert), the
  `ASSIGNMENTS` const **and §4's inventory decrement**: §4 reads from a table
  that will no longer exist, and with decision 5 retracted there is no decrement
  to move anywhere. Update `down()` and the header doc-comment that claims
  "31 equipment assignments".

## Endpoints

`backend/src/api/equipment.rs`, registered in `api/mod.rs` (`pub mod equipment;`
+ `.configure(equipment::config)`):

| Route | Behaviour |
|---|---|
| `GET /api/equipment` + `GET /equipment` | 200 `{status,data:[EquipmentRow]}`, ordered by asset name then serial |
| `POST /api/equipment` + `POST /equipment` | 201; body `{asset_id (required), description?, work_center_id?, work_station_id?, pos_x?, pos_y?}`; `serial_number` never accepted from the client |
| `GET /api/equipment/{id}` | 200 \| 404 |
| `PUT /api/equipment/{id}` | 200 \| 404; merge, with explicit-`null` clearing the placement columns |
| `DELETE /api/equipment/{id}` | 200 `{status,message}` \| 404 |

- Dual prefix on the **collection** only, per `tools.rs:8-12`.
- The id path is **one** `web::resource("/api/equipment/{id}")` carrying
  get/put/delete, `/api`-only. `assets.rs:34-43` documents that registering the
  same path twice leaves the second set unreachable (silent 405), and
  `assets_api_test.rs:609-620` proves the trap. No static sub-paths anywhere.
- Envelope and the `unprocessable` / `not_found` / `server_error` + `opt_str`
  helper trio copied from `work_stations.rs:20-40`.
- `EquipmentRow` = `#[serde(flatten)]` equipment row + `asset_name` +
  `asset_code`, mirroring `tools_service::ToolRow`. Two joined fields, not one:
  `WorkCenterMap.tsx` renders `{assetCode, name}` on the station node.

**No stock coupling — decision 5 retracted.** `PUT` setting `work_station_id`
records where the machine stands and nothing else; clearing it clears the link.
The decrement, the zero-stock 422 and the "hand the stock back if the write
fails" compensation are all gone, along with `move_stock` in this file and
`return_equipment_to_stock` in `work_stations_service.rs` (and its call from
`delete_work_station`).

**Removed:** `POST /api/work-station-assets/{work_station_id}` and
`DELETE /api/work-station-assets/{id}`, plus `assign_asset_to_station`,
`unassign_asset_from_station`, `find_station_asset`,
`get_station_asset_by_id`, `return_equipment_to_stock` and
`get_all_station_assets` in `work_stations_service.rs`.

**Changed:** `station_json` builds its `equipment` array from
`equipment WHERE work_station_id = s.id`.

## Assets API accepts the flag (decision 6)

- `backend/src/api/assets.rs:369` — replace `is_equipment: ActiveValue::NotSet`
  with a read from the request body. Do the same in the update handler if it
  touches the column.
- Update the contract comment on `Asset.isEquipment` in
  `frontend/src/types/index.ts:13-19`, which currently says "Read-only — the
  seed decides it", and the matching note in `backend/src/models/assets.rs`
  `categories()`.
- The Assets create/edit form needs an affordance to set it, or the API change is
  unreachable. Locate the form (the Add-Asset wizard / `Assets.tsx`) and add a
  toggle.
- `seed_invariant_test.rs`'s count of 31 is about the *seed*, not runtime, so it
  is unaffected.

## Frontend

- `frontend/src/types/index.ts` — add a snake_case `Equipment` interface
  (`id`, `asset_id`, `asset_code`, `asset_name`, `serial_number`, `description`,
  `work_center_id: number|null`, `work_station_id: number|null`, `pos_x`,
  `pos_y`, timestamps). Delete `WorkStationAsset` (:226-237); retype
  `WorkStation.equipment?: Equipment[]` (:211-225).
- `frontend/src/services/api.ts` — add an `equipment` namespace copying the
  `vendors` four-verb block (:250-267) verbatim. Never re-implement
  `jsonResponse<T>` (:7-14).
- `frontend/src/pages/Equipment.tsx` (new) — Tools.tsx's shell *and* its
  accordion, after review asked for exact parity: a `groups` memo keyed on
  `asset_id` with the asset name heading the group, `?type={asset_id}` stamped
  via `history.replaceState`, one group open, and
  `expandedAssetId = drawer ? drawer.asset_id : expandedType` so Back restores
  the accordion around the drawer. The detail drawer carries Tools'
  "Scan to identify" QR panel over the server-generated `serial_number`
  (client-rendered by `react-qr-code`, nothing stored — no backend change) and a
  **Location** panel whose value links to
  `/work-centers/{work_center_id}?station={work_station_id}&equipment={id}` —
  the station's drawer reopens on Back, and `?equipment=` lights up that one
  machine's chip inside its station box. No Position field. Not `DataPage`: it has no drawer
  slot, no form slot, and its only live consumer is a demo whose add button is
  an `alert()`. `utils/workInstructionRouting.ts` is untouched — the equipment
  destination is inlined here rather than bolted onto `toolDestination`.
- `frontend/src/pages/WorkCenters.tsx` — rewrite `equipmentFetch` (~492-504) to
  one `api.equipment.getAll()` filtered to `work_station_id == null`, matched on
  `asset_name`/`serial_number`, mapped to `{id, label, sublabel}`. Rename the
  assign/unassign params to `equipmentId`; drop the `api.inventory.getAll()`
  join. `onSelect={(o) => onAssign(station.id, o.id)}` (:216-219) needs no markup
  change — only the id it carries changes meaning, from asset id to equipment
  instance id.
- `frontend/src/components/WorkCenterMap.tsx` (~:263) — second consumer of the
  old camelCase shape; retarget to `asset_code` / `asset_name`. **Miss this and
  the floor plan's station labels break.** It also carries the `?equipment=`
  highlight: `StationNodeData.equipment[].highlighted`, set in `buildNodes` by id
  equality against a new `selectedEquipmentId` parameter, rendered as a violet
  ring on that one chip so the machine you came from is findable at a glance.
- `frontend/src/App.tsx` — `case 'equipment': return <Equipment />;` in
  `renderPage()`. No `MODULE_SLUGS` entry (`bom↔boms` is the only special case).
- `frontend/src/components/layout/Sidebar.tsx` (~:177) — a nested `settings`
  child beside Tools; same className template, a lucide icon (e.g. `Factory`).

## Seed

`backend/src/migration/d20261224_041_seed_equipment.rs`. House discipline as
d030/d039: one `const` array + `exec_raw_sql`, resolve by **code** (never id),
idempotent, `down()` removes exactly what `up()` inserted.

- 43 placed instances — the 31 stations d030 used to name, plus 12 second ones.
  Twelve machine types carry two instances and six of those span two work
  centers (grinding/deburr, inspection & NDT, thrust-structure test, weigh,
  lift), so "one asset, many instances" is visible without hand-creating rows.
  The placed guard is `(asset_id, work_station_id)`, **not** asset-scoped: an
  asset-only guard is exactly what would have capped one instance per type.
- 6 unplaced instances — one extra of each of six types that already has a
  placed one, guarded on "no unplaced row yet" so a re-run adds nothing. They
  keep the WorkCenters picker non-empty.
- **No inventory decrement.** `inventory` keeps d029's qty-1 aggregate and its
  qty-1 ledger row per asset, untouched, and `down()` mirrors nothing back.
- `work_center_id` derived from the station row, not hardcoded.
- `description` inherits the asset's.
- `down()` scoped by `asset_code`, **not** `DELETE FROM equipment` — users can
  now create rows, and a wholesale delete would take those with it. Caveat for
  the doc comment: a hand-created instance of a seeded asset is removed too,
  because `equipment` has no natural key finer than `asset_id`.

Do **not** touch `assets.is_equipment` or its count.

## Tests

- **`backend/tests/api/equipment_api_test.rs`** (new) — drives the real actix
  router, mirroring `work_stations_api_test.rs`'s reasoning that service tests
  cannot see a route-shadowing 405. Cover: GET list 200 with `asset_name` joined;
  bare-prefix GET reachable; GET by id 200 / unknown 404; POST valid 201 and the
  row appears; POST missing or unknown `asset_id` 422; POST with a
  client-supplied `serial_number` ignored; PUT merge (absent `work_station_id`
  keeps its value, per `work_stations_api_test.rs:186-197`); PUT
  `{"work_station_id": null}` clears; **placing and un-placing both leave
  `inventory.quantity` at d029's 1, and a second instance of an already-installed
  asset places fine** (decision 5 retracted); DELETE 200 then 404.
- **`backend/tests/services/seed_invariant_test.rs`** — `equipment` has 49 rows
  (43 placed + 6 unplaced); placed rows have non-null `work_station_id` whose
  center matches; the 6 spares have both NULL; at least six machine types stand
  in two different work centers. The `is_equipment == 31` block and the
  `equipment_items` ledger counts stay — they count *assets*, not instances —
  and the stock assertion flips to `Some(1)`: d029's untouched aggregate.
- **`backend/tests/api/work_stations_api_test.rs`** — the "free a seeded
  equipment unit via `DELETE /api/work-station-assets/{id}`, then assert stock
  returns to 1" test becomes `test_delete_station_unplaces_its_equipment`: move a
  seeded machine onto a new station, delete the station, assert the registry row
  survives unplaced and that stock never moved. Keep station CRUD 422/404
  coverage and the per-station `equipment` array assertion.
- **`backend/tests/services/work_stations_service_test.rs`** — delete
  `test_assign_and_unassign_equipment` (:121-160); its contract no longer exists.
  Replacement coverage is the PUT-clears-placement case above.
- **`backend/tests/api/assets_api_test.rs`** — add a create case with
  `is_equipment: true` (decision 6).
- **`backend/tests/services/inventory_items_service_test.rs`** — the
  `binned.len() == 41` assertion and lot-sum loop still hold: equipment ledger
  rows stay unbinned, and each asset's aggregate (1) still equals its ledger row
  (1). Comment-only.
- No new frontend test. The picker change is a fetch-body swap and a type retarget
  with no new branching; the repo's only vitest files cover pure utils and there
  is no component-test harness.

## Verification

```bash
docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo check && cargo test"
docker exec crucible-dev-container sh -c "cd /workspace/frontend && npx tsc --noEmit"
```

Migrations run in every test DB, which is what proves the edited `m028` + `d030`
and the new `m040` + `d041` end to end. `npx tsc --noEmit` catches the
`WorkCenterMap`/`WorkCenters` type retarget. **`npm run lint` has never worked in
this repo** (no ESLint config) — do not use it as a gate.

Manual pass on the live app: it runs in k3d via port-forward `:3000`, so a
frontend change needs an image rebuild and redeploy before it is visible. Check
(a) the Equipment page groups 49 machines into 31 accordion groups, expanding one
showing its instances with serials; (b) the instance drawer's QR scans and its
Location link opens the station with that drawer, and Back restores the open
group; (c) the station drawer's picker lists unplaced instances and assigning one
places it; (d) the floor map's station labels still render.

Reindex Qdrant after edits, per CLAUDE.md.

## Risks

- **`work_station_assets` deletion was the load-bearing risk.** See "Verification
  correction": the sweep found the station drawer to be its only caller, so the
  table is gone and the `equipment_id` fallback was not needed.
- **The picker offers only *unplaced* instances.** The seed keeps 6 of them, so
  the list is never empty out of the box, but placing every instance empties it —
  un-place one before moving it.
- **Migration order is unforgiving.** `m040` drops the table; `d030` must stop
  writing to it in the same commit. Edit either alone and every test DB fails to
  build. Editing `d030` in place does **not** apply to a database that already
  ran the old version.
- **Two consumers of the old camelCase equipment shape**, not one: the station
  drawer and `WorkCenterMap.tsx`. Miss the map and the build fails on
  `eq.assetCode`.
- Deleting an asset whose type still has instances hits `ON DELETE RESTRICT` and
  surfaces a raw Postgres string through the generic 500 arm — the house's
  existing behaviour for every delete. No pre-check added.
- `work_center_id` and `work_station_id` are written independently, so a
  hand-rolled PUT can record a station in a different center than the one
  recorded. The picker always sends a consistent pair. Server-side derivation was
  considered and skipped as unasked-for.
- Decision 6 widens what the Assets API accepts, contradicting a contract the
  2026-12-18 fix deliberately set. The comment updates are part of the change, not
  optional.
