# Round 3c — cabinet STI redesign + tool-instance registry (asset types, SN/QR, grouped view)

Date: 2026-12-20 · Branch: `feature/work-instruction-step-routing` · Status: approved (supersedes the
client-side cabinet approach in [2026-12-20-tool-cabinets-design.md](2026-12-20-tool-cabinets-design.md)
and the first cut of this doc, which shipped wall-flush placement purely client-side)

## Context

Round 3a (tools registry) and 3b (tool cabinets on the Work-Center map) are built but uncommitted on
the branch. Screenshot review of the live app produced four fixes; design discussion then **grew item 2
into a storage redesign and rethought the tool registry into a tool-instance model**. This is a full
feature set, not touch-ups.

**Touch-ups**

1. **Cabinet tool selection lost on Back.** Click a tool in a cabinet's side-panel → the tool's registry
   page opens → Back returns to the Work-Center page with the cabinet panel closed and nothing selected.
2. **WO side-panel Asset text is inert.** It should link to the Asset page; Back restores the panel.
3. **Work instructions not attached to every Production WO.** Only WO-003 and WO-005 have an attached
   instruction; every asset and WO in Production should show ≥1 work instruction.

**Storage redesign (grew from "draw the cabinet flat against the wall")**

4. Cabinets become **stored polygons — `work_stations` rows carrying an `is_cabinet` flag (single-table
   inheritance)**. They read as a wall-flush closet in top view (wider than deep), a work center can have
   several, and the backend places them wall-flush at create; placement is edited over time as floorplans
   change.

**Tool-instance rework**

5. **Tool instances:** the same tool *type* exists in many work centers, each a separate row tracked by a
   **serial number**. The registry flips from a list-of-types to a list-of-physical-tools.
6. **Tool types are Assets:** one asset record per tool type; tool instances FK to it and inherit its
   name. The asset is a **link** on the Tools list page and the tool detail panel.
7. **Grouped Tools page:** rolled-up view by type (accordion); expanding shows which work centers hold an
   instance, each entry deep-links to the WC focused on the cabinet + tool; **Back maintains focus**, not
   reset.
8. **WI tool bubbles:** resolve to the instance assigned to the step's work center; **if none there, show
   no entry — no defaults**. It must be explicitly assigned.
9. **SN is auto-generated** by the backend (unique, read-only — never typed by a user) and shown as a
   **QR code + read-only text** for floor scanning.
10. **Seed:** tool instances (one per mentioning center, with SN) + cabinet rows.

### Goals

- One physical-tool record per (type, work center), with a scannable serial number.
- Cabinets are first-class stored geometry that participates in collision/placement like stations.
- Navigation never loses context: Back from a tool returns to the exact cabinet/tool focus; Back from the
  grouped Tools page restores the expanded type.

### Non-goals

- Editing cabinet geometry through a polygon editor — drag-to-move + delete reuse the station paths.
- `routes`/`route_steps` — still deferred per the step-routing design.

## Decisions

- **1 — stamp `?tool=` on the current history entry before navigating.** `moduleNavigator` pushStates, so
  Back lands on the Work-Center entry and the page's existing `?tool=` deep-link handler reopens the
  cabinet with that tool selected on remount. Rejected: `history.back()` logic on the Tools page — it
  would bypass the deep-link machinery built for WI-step tool links.
- **2 — cabinets are `work_stations` (single-table inheritance), not a separate table, not client-side.**
  - Discriminator: **`is_cabinet BOOLEAN NOT NULL DEFAULT FALSE`** — a dedicated boolean, *not* reusing
    `kind` (functional category) or overloading it. Matches the `is_equipment` tag pattern.
  - Cabinets store an **SRID-0 `shape` polygon** like stations (canvas pixels). A center can have several.
  - **Why STI:** cabinets inherit the whole station machine — CRUD, drag-to-move, spatial collision.
    `find_free_spot`/`shape_fits` already check `work_stations`, so a cabinet automatically becomes an
    obstacle a new station can't be dropped on; a separate table would force re-adding that.
  - **Cost:** cabinets appear in every station query, so station-specific pickers must exclude them — the
    equipment-assign picker and the routing "pin to station" picker. WO queues stay clean by construction
    (queues derive from steps pinned to stations; no step pins to a cabinet).
  - **`findWallSpot` moves to the backend:** a wall-flush default-at-create helper in the stations
    service, analogous to `find_free_spot` (corner-based point-in-polygon + horizontal-edge scan,
    `WALL_GAP=4`, `EDGE_STEP=10`, `CONTAIN_EPS=2`). The client-side `findWallSpot` in
    `workCenterLayout.ts` is **removed**.
  - **Tools are shelved in one cabinet:** a tool keeps `work_center_id` *and* names the `work_stations`
    row it sits in (`work_station_id`, `ON DELETE SET NULL`), so the Tools page focuses the exact closet
    instead of "the first cabinet in the center". Supersedes the original center-level placement call —
    with two cabinets per center that answer was ambiguous. The first cabinet also lists a center's
    unshelved tools, so deleting one can never hide a tool.
- **3 — the link button is the only new code.** The WO drawer is route-owned (`/work-orders/{woId}`) and
  board selection persists in localStorage, so Back restoration is free.
- **4 — attachments only, no new instructions.** Each of the six 9100-range instructions already pairs
  1:1 with a d032 WO by title (and asset); extend `ATTACHMENTS` to all six pairs. A DB-wide reading
  (~60 assets) would mean work instructions for purchased fasteners and lab equipment — the domain
  doesn't support that. Scope: the three production assets on the WO board (ASSET-058/059/060) and their
  six WOs.
- **Tool types are Assets (tool instances in one table).** One `assets` record per tool type (e.g.
  "Calibrated torque driver"); `tools` FKs to it via `asset_id` and **drops its own `name` column** — the
  asset's name *is* the tool name. Grouping keys off `asset_id` (a stable FK, not a fragile name string),
  and the asset gives the "Asset is a link" to its page for free. Rejected: a separate `tool_types`
  table — the Assets model already is a typed, linkable registry; reusing it avoids a parallel structure.
- **`tools` schema: `asset_id` + `serial_number`, no `name`.** `asset_id INTEGER REFERENCES assets(id)`
  (ON DELETE RESTRICT), `serial_number VARCHAR NOT NULL UNIQUE` (generated by the backend on create —
  never accepted from the client), `work_center_id` stays. The tools API returns each instance with its
  **asset name joined in**, so display + WI resolution use the type name without the frontend
  re-fetching assets. Rejected: keeping a denormalized `tools.name` — two sources for one name invites
  drift.
- **Tool-type assets are categorized as tooling** so they're distinguishable from machines (mechanism —
  existing asset category vs. a tag — settled against the assets schema at build time). They are real
  assets with pages; whether they also appear on the main Assets board is a display question (default:
  show, categorized; filtering them out is a one-line follow-up if it clutters).
- **SN display: QR + read-only text.** Backend generates a unique, readable SN; frontend renders a
  scannable QR (small library, e.g. `react-qr-code`) beside the read-only SN text on the tool detail.
  Rejected: text-only — the user wants floor-scannable codes.
- **WI tool bubbles: instance-in-the-step's-center, else nothing.** A step's required-tool phrase
  resolves to the tool row whose **asset name matches** AND whose `work_center_id` = the step's center.
  No such row → **render no entry** (no fallback to another center, no type-group link). The tool must be
  explicitly assigned to that center to appear.
- **Grouped Tools page is custom** (today it's a flat `DataPage` table). It persists the expanded type +
  focused instance in the URL so **Back restores focus**. `/tools/{id}` instance detail stays — the
  cabinet drawer's "Open in Tools registry" link and item 1's Back flow depend on it.
- **Seed placement stays derived from mentions, by exact trimmed-string equality.** "Calibrated torque
  driver" vs "Calibrated torque wrench" vs "torque multiplier" are near-twins; substring matching would
  cross-wire them. What changes: one instance **per mentioning center** (not one at first mention),
  each with a generated SN, plus one tooling asset per distinct phrase.
- **`m036` + `d037` are unshipped → edit in place** (no new migration for the tools changes;
  destroy-and-redeploy applies them). The `is_cabinet` column on `work_stations` is a **shipped** table →
  new migration.

## Changes (build order: spec doc → backend → frontend → seed)

### Tool-instance registry — backend

- `backend/src/migration/m20261220_036_create_tools.rs` (edit in place): drop `name` (and its UNIQUE);
  add `asset_id INTEGER REFERENCES assets(id) ON DELETE RESTRICT` + `serial_number VARCHAR(64) NOT NULL
  UNIQUE`; keep `description`, `work_center_id`, timestamps, `tools_center_idx`.
- `backend/src/migration/d20261220_037_seed_tools.rs` (edit in place): for each distinct `required_tools`
  phrase, find-or-create a tooling asset (named by the phrase), then insert one tool instance **per
  center whose steps mention the phrase** (each with a generated unique SN). Idempotency guard changes
  from `NOT EXISTS (name)` to `NOT EXISTS (asset_id + work_center_id)`.
- `backend/src/models/tools.rs`: replace `name` with `asset_id` + `serial_number`.
- `backend/src/services/tools_service.rs`: `get_all_tools` joins `assets` to return the type name;
  `create_tool` takes `(name, description, work_center_id)`, find-or-creates the tooling asset by name,
  and generates a unique SN (readable sequential scheme).
- `backend/src/api/tools.rs`: POST accepts name/description/work_center_id; blank name → 422; duplicate
  SN → 422 (replaces duplicate-name 422). SN is server-generated, never client-supplied.

### Tool-instance registry — frontend

- `frontend/src/types/index.ts`: `Tool` — drop `name`, add `asset_id`, `asset_name`, `serial_number`.
- `frontend/src/pages/Tools.tsx`: replace the flat `DataPage` with a **grouped accordion** — one row per
  tool type (asset name **linked to `/asset/{asset_id}`** + instance count), expand → its instances
  (center + SN), each center entry deep-links via `toolDestination` → `/work-centers/{wc}?tool={id}`.
  Persist expanded type + focused instance in the URL so Back restores focus. New-Tool dialog: name,
  description, location (SN is auto — not a field). Keep `/tools/{id}` detail (type name linked,
  SN + QR, description, location).
- `frontend/src/services/api.ts`: `tools.create` sends name/description/work_center_id (no SN).
- Add a QR renderer dependency (e.g. `react-qr-code`); render QR beside read-only SN on tool detail.

### WI tool bubbles

- `frontend/src/utils/workInstructionRouting.ts`: for each step, resolve each required-tool phrase to the
  tool instance whose **asset name matches AND `work_center_id` = the step's `work_center_id`**; no
  match → **no entry**. `toolDestination` stays for the grouped page + cabinet deep-links.
- `frontend/src/pages/WorkInstruction.tsx`: render a bubble only for a resolved instance; the step's
  `work_center_id` comes from the steps API.

### Cabinet as `work_station` (STI) — backend

- New migration `m20261220_038_work_station_is_cabinet.rs`: `ALTER TABLE work_stations ADD COLUMN
  is_cabinet BOOLEAN NOT NULL DEFAULT FALSE`; register in `migration/mod.rs`.
- `backend/src/models/work_stations.rs`: add `is_cabinet: bool`.
- `backend/src/services/work_stations_service.rs`: add `find_wall_spot(db, center_id, width, height)` —
  port the wall-flush algorithm (corner-based point-in-polygon + horizontal-edge scan; obstacles =
  existing station shapes) returning the cabinet's top-left `{x, y}` or `None`. Reuse `shape_map`.
  `find_free_spot`/`shape_fits` stay **unchanged** — cabinets become obstacles automatically.
- `backend/src/api/work_stations.rs`: the create handler accepts `is_cabinet`; when `is_cabinet` and no
  shape is supplied, default to `find_wall_spot` with the closet footprint (**160×44**) instead of
  `find_free_spot`'s 160×100. Update/delete handlers unchanged (STI reuse).
- Picker exclusion: the equipment-assign picker and the routing "pin to station" picker list only
  `is_cabinet = false` stations.

### Cabinet as `work_station` (STI) — frontend

- `frontend/src/types/index.ts`: `WorkStation` gains `isCabinet?: boolean`.
- `frontend/src/components/WorkCenterMap.tsx`: `buildNodes` branches on `isCabinet` — those stations
  become cabinet nodes positioned by their **stored shape** (not the old computed `CABINET_SIZE`
  rectangle). Redraw the cabinet as a wall-flush closet (two door-swing arcs + dashed shelf line) sized
  by its polygon. Keep the `node.type === 'cabinet'` → `onCabinetClick` wiring; drag reuses the station
  `translateRing` path.
- `frontend/src/pages/WorkCenters.tsx`: add an **"Add cabinet"** affordance → POST a work station with
  `is_cabinet: true` (backend places it wall-flush); drag/delete reuse the station paths. The
  tool-cabinet drawer lists the **center's tools** (filter by `work_center_id`); remove the old
  client-side `setCabinetSpot` / `getFreeSpot(CABINET_SIZE…)` / `findWallSpot` import.
- `frontend/src/utils/workCenterLayout.ts`: **delete** the client-side `findWallSpot` (moved to backend).

### Touch-ups

- `frontend/src/pages/WorkCenters.tsx` (item 1): `openToolPage` helper — `history.replaceState` stamps
  `?tool=<id>` onto the current entry, then `moduleNavigator.navigateTo(\`/tools/${id}\`)`;
  `ToolCabinetDrawer` gains an `onOpen` prop used by its tool bubbles and the selected-tool link.
- `frontend/src/pages/WorkOrders.tsx` (item 3): the Asset `PanelField` becomes a violet link button
  (`text-left text-violet-400 transition-colors duration-150 hover:text-violet-300`) →
  `/asset/{asset_id}`; plain `—` when null.

### Seeds

- `backend/src/migration/d20261219_034_seed_work_instructions.rs` (item 4, edit in place): `ATTACHMENTS`
  two pairs → six (9101→WO-001 … 9106→WO-006); UPDATE loop and `down()` unchanged.
- New `d20261220_039_seed_cabinets.rs`: insert one or two `work_stations` rows with `is_cabinet = true`
  and wall-flush `ST_SetSRID(ST_GeomFromGeoJSON(...), 0)` shapes into a couple of seeded centers
  (resolve the center by code — house rule). Existing stations default to `is_cabinet = false`.

## Tests & verification

- `backend/tests/api/tools_api_test.rs`: duplicate-name 422 → **duplicate-SN 422**; keep blank-name 422;
  update spot mappings (instances across centers, keyed by asset name); SN-uniqueness assertion.
- `frontend/src/utils/workInstructionRouting.test.ts`: bubble resolution — instance in the step's center
  links; **no instance → no entry**; `toolDestination` placed/unassigned branches.
- `workCenterLayout.test.ts`: remove the client-side `findWallSpot` describe block (function deleted).
- Backend: `find_wall_spot` unit test (wall-flush placement, obstacle avoidance, `None` on a too-small
  floor); create-station test for the `is_cabinet` default-placement branch; picker-exclusion
  assertions where those endpoints have tests.
- Devcontainer: `cargo check && cargo test` (backend — migrations run in every test DB, proving the
  edited m036/d037/d034 + new m038/d039), `npm run build && npx vitest run` (frontend). No lint (never
  configured).
- User destroys + redeploys the cluster, then spot-checks: cabinets as wall-flush closets (stored
  polygons); Add cabinet places/drags/deletes; pickers exclude cabinets; WO queues clean; Tools page
  groups by type → expands to centers → QR + read-only SN on detail → asset links; cabinet → tool →
  Back restores selection; WI bubble links only when the tool is in the step's center; WO drawer →
  Asset → Back; `/work-orders` edit pages for WO-001/002/004/006 show non-empty instruction tables.

## Risks

- **Cabinet leakage:** every `work_stations` query may now return cabinets. The map wants them; the
  equipment/routing pickers must exclude them. Audit station list/count consumers at build time.
- **Tool types as assets clutter the Assets registry** — mitigated by categorizing them as tooling;
  filtering them from the main board is a one-line follow-up if it's noisy.
- **WI "no entry" for unassigned tools** means a required tool can be invisible on a WI until it's
  explicitly assigned to that center — intentional, but flagging it.
- **Exact-string phrase matching** still depends on the asset name equalling the `required_tools`
  phrase; seed-derived names are safe, user-typed near-twins won't match.
- `find_wall_spot`'s corner-based containment is only exact for rectangular/concave-safe floors — fine
  for every seeded shape; a `shortcut:` comment marks when to upgrade.
- **QR renderer adds a frontend dependency** (`react-qr-code` or similar).
- In-place edits to m036/d037/d034 won't re-run on an already-migrated DB (their `WHERE NOT EXISTS`
  guards make the new rows no-ops there) — destroy-and-redeploy is the mitigation, as with m035.