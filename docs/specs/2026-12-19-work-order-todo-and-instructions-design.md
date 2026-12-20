# Work-Orders: ToDo lane, Create-WO page, Work-Instructions (catalog attach + steps page)

**Date**: 2026-12-19 · **Status**: approved · **Branch**: `feature/add-work-orders`

Amends the in-flight Work-Orders board (`docs/specs/` has no prior WO-board spec; the board
itself landed uncommitted on this branch: `m20261219_031` statuses, `d20261219_032` seed,
`api/work_orders.rs` create/update, `pages/WorkOrders.tsx`).

## Context

The Work-Orders page (`frontend/src/pages/WorkOrders.tsx`) has a sidebar of Make assets and a
swimlane board, but the sidebar is **empty on a fresh DB**: its filter is
`procurementType=make && statusKey=queued_for_production` (`WorkOrders.tsx:91`), while the three
seeded production assets (ASSET-058 Rocket, ASSET-059 First-Stage Engine, ASSET-060 Engine Frame —
the assets d032's six work orders hang off) are seeded `released_to_production` /
`released_as_prototype`, category `part_design` (`d20261213_020:213`, `d20261213_019:218-219`).

The user wants the full handoff loop demoable:

1. Seed queued-for-production Make assets so the sidebar populates.
2. A new **ToDo** status/lane preceding Work In Progress.
3. Asset cards draggable **only** into ToDo; dropping one opens a **Create Work-Order page**
   (asset locked/greyed, quantity/priority/notes, work-instructions section).
4. Work instructions are attached to a WO **by Work-Instruction ID from a seeded catalog**
   (user-confirmed choice). Clicking an instruction row navigates to a **Work-Instructions page**
   listing its steps; clicking a step shows the instruction name + the asset's CAD diagram in a
   small window on the right (reuse `CadViewer`).
5. A work order cannot move ToDo → In Progress until its attached instructions are **approved**;
   a warning banner on the WO form states this.

## Scope

**In:** seed flip; `todo` status; drag-to-ToDo navigation; WO create/edit page; instruction
attach-by-ID + approve; approval gate (backend-enforced); instruction catalog + steps seed;
Work-Instructions detail page (steps + CAD); tests.

**Out (explicit or deferred):** Work-Instructions **sidebar item** (user: out-of-scope — the page
exists by route only); step editor UI; instruction delete/detach UI; editing instruction text;
react-router (app has none — path segments only); `.FCStd` rendering.

## Approaches considered

- **Instruction content source** — (a) attach from a seeded catalog by ID (**chosen**, user
  picked); (b) author instructions inline on the WO form + a step editor (bigger build: step CRUD
  API + UI); (c) inline authoring with seed-only steps (steps page empty for runtime WOs).
- **WO↔instruction link** — `work_instructions.work_order_id` column (**chosen**): the existing
  `work_orders.work_instruction_id` is a singular FK and cannot hold a table of rows; the column
  is nullable and additive. The singular FK stays untouched (legacy).
- **Approval path** — Approve button on draft rows in the WO form (**my call**): the
  Work-Instructions module was ripped from the menu (2026-12-16 teardown), so nothing else in-app
  can approve; the catalog seeds approved + draft rows so the gate is demoable. Alternatives
  rejected: a full status dropdown per row (more UI than asked), approval outside the app (gate
  dead in-app).
- **Drag mechanics** — native HTML5 drag events, as the board already uses (`useEdgeAutoScroll`);
  no new dependency.

## Phase 1 — board, seeds, WO form, gate

### Backend

- **Seed flip (edit in place, house rule)** — `backend/src/migration/d20261213_019_seed_engine_subtree.rs`
  and `d20261213_020_seed_first_stage_vehicle.rs`: after the MAKE_ASSETS loop, a small
  `exec_raw_sql` UPDATE flipping ASSET-059/060 (d019) and ASSET-058 (d020) to
  `status='queued_for_production'::asset_status_type`, `category='production'`. They then also
  render as handed-off mirror cards on the Development board (intended, per 2026-12-18 spec).
  `down()` needs no change (rows deleted by NEW_ASSET_CODES already). *Existing DBs keep old
  values until recreated (`ON CONFLICT DO NOTHING`).*
- **New migration `m20261219_033_work_order_todo.rs`** (registered in `migration/mod.rs` vector
  between d032 and m026 — m026's column drop stays last):
  `ALTER TYPE work_order_status_type ADD VALUE 'todo';` +
  `ALTER TABLE work_instructions ADD COLUMN work_order_id INTEGER REFERENCES work_orders(id);`
  (no seed uses `todo` in-transaction; PG-safe). `down()` no-ops with a comment (PG can't drop
  enum values; nullable column left in place is harmless).
- **`backend/src/models/work_orders.rs`**: add `WorkOrderStatus::ToDo` (`string_value="todo"`) +
  `FromStr` + `Display` arms; update the enum docblock (8→9 values, todo leads the production lanes).
- **New `backend/src/models/work_instructions.rs`**: SeaORM entity for the existing m001 table
  (id, asset_id, product_id, version, title, description, content, status enum, created_by,
  approved_by, approved_at, effective_date, created/updated) **+ `work_order_id`**. Mirror the
  `DeriveEntityModel` + `DeriveActiveEnum` status pattern from `models/work_orders.rs`.
- **New `backend/src/services/work_instructions_service.rs`**: `get_all` (optional
  `work_order_id` filter), `get_by_id`, `create` (attach), `update` (approve). House doc-comment style.
- **New `backend/src/api/work_instructions.rs`** (template: `api/work_stations.rs` envelope
  helpers — `unprocessable`/`not_found`/`server_error`, every handler `Ok(HttpResponse)`):
  - `GET /api/work-instructions` (catalog; optional `?work_order_id=` / `?asset_id=` filters)
  - `POST /api/work-orders/{id}/instructions` body `{instruction_id}` → attach (sets
    `work_order_id`; 422 unknown WO/instruction id, 409/422 already attached)
  - `PUT /api/work-instructions/{id}` (status approve; only `status` for now)
  Register in `api/mod.rs` + `models/mod.rs` + `services/mod.rs`.
- **`backend/src/api/work_orders.rs`**:
  - `create_work_order`: forced status `in_progress` → `ToDo` (docblock update: new cards land in
    the first lane, ToDo).
  - `update_work_order`: before applying a status change to `InProgress`, if current status is
    `ToDo`, fetch attached instructions; block with 422 unless ≥1 and all approved/active.

### Frontend

- **`frontend/src/utils/workOrderLanes.ts`**: prepend `{ key: 'todo', label: 'ToDo' }` to
  `WORK_ORDER_LANES`. Update `workOrderLanes.test.ts` (six lanes, todo first).
- **`frontend/src/pages/WorkOrders.tsx`**:
  - Sidebar rows: `draggable`, `onDragStart` sets `asset:{id}`; click-select unchanged.
  - WO cards: `onDragStart` sets `wo:{id}`.
  - Drop handler parses the prefix: **asset drag accepted only by the ToDo lane** →
    `moduleNavigator.navigateTo('/work-orders/new/' + assetId)` (no PUT); WO drag → existing
    status-only PUT (ToDo now a valid target). Lane `onDragOver` highlight gated on drag kind
    (track kind in state at `onDragStart`); non-ToDo lanes ignore asset drags.
  - "New Work-Order" button: navigate to `/work-orders/new/{selected.id}` instead of the
    `useDialog` form — **delete** the dialog form block and the `useDialog` import if unused.
  - Card drawer (`SideDrawer`): add an **Edit** button → `/work-orders/edit/{wo.id}`.
  - Route parsing at top (precedent `Assets.tsx` + `moduleNavigator.subscribe` for back/forward):
    `/work-orders/new/{assetId}` and `/work-orders/edit/{woId}` early-return the new form page;
    everything else renders the board as today.
- **New `frontend/src/pages/WorkOrderForm.tsx`** (create + edit in one component, mode from route):
  - House header + back button (pattern: `Inventory.tsx` edit page).
  - **Warning banner** (amber, verbatim user copy):
    `Work-Order's Work Instructions need to be approved, before it can be moved to "In Progress"`.
  - Asset field: disabled input showing `assetCode — name` (locked to the WO).
  - Quantity (number ≥1), Priority (low/medium/high select), Notes (textarea) — reuse
    `inputClass`/`labelClass` constants.
  - **Work Instructions section**: table of attached instructions — ID, title, version, status
    bubble; row click → `navigateTo('/work-instructions/' + id)`; draft rows get an **Approve**
    button; an "Add work-instruction" control takes an instruction ID (datalist/input of the
    catalog, unattached rows) → attach POST. Edit mode loads existing attachments; create mode
    collects IDs and attaches after WO creation.
  - Submit: create → `api.workOrders.create({...})` → attach loop →
    `localStorage.setItem('work-orders-asset', assetId)` → back to `/work-orders`. Edit → PUT
    quantity/priority/notes (+ attachment changes) → back. Errors via the existing `msg()`/
    `setError` pattern.
- **`frontend/src/services/api.ts`**: extend the `workOrders` client with
  `getInstructions(woId)` / `attachInstruction(woId, instructionId)`; add instruction catalog
  methods (`getWorkInstructions()`, `approveInstruction(id)`). Follow the file's existing
  client-builder shape. No module-navigator changes needed (routes resolve by first path
  segment; `SLUG_MODULES` identity covers `work-instructions`).

### Tests (Phase 1)

- `backend/tests/api/work_orders_api_test.rs`: create now lands in `todo`; add a gate test —
  todo WO with no/draft instructions → PUT `in_progress` = 422; attach + approve a catalog
  instruction → PUT succeeds. Add instruction-route reachability asserts (405/404 envelopes).
- `frontend/src/utils/workOrderLanes.test.ts`: six lanes, `todo` first; Other-lane bucketing
  unchanged.
- Any Rust test enumerating `WorkOrderStatus` variants/`from_str` arms gets the `todo` case.

## Phase 2 — Work-Instructions page (steps + CAD)

- **Seed `d20261219_034_seed_work_instructions.rs`** (registered after m033; house discipline:
  const array + `exec_raw_sql`, resolve ids by code/number, `WHERE NOT EXISTS` idempotence,
  explicit `down()`): catalog of ~5-6 `work_instructions` rows across ASSET-058/059/060
  (title, version `1.0`, description, `content`, status — mix of `approved` and `draft` so the
  gate demo works) + `work_instruction_steps` rows per instruction (step_number, description,
  required_tools, safety_precautions, quality_checkpoints, estimated_time — per the m001/
  `docs/db_schemas/mes_schema.md` columns). Also attach two instructions to d032 WOs
  (`UPDATE work_instructions SET work_order_id=…` by `work_order_number`) so the board's edit
  page shows non-empty tables on a fresh DB.
- **New `frontend/src/pages/WorkInstruction.tsx`** + `App.tsx` `case 'work-instructions'`
  (page parses `{id}` from `window.location.pathname`, precedent `Assets.tsx`):
  - Header: instruction title + version + status bubble (house badge patterns).
  - Left: steps list (step number, description, tools, est. time). Click a step → right pane:
    step detail (description, required tools, safety precautions, quality checkpoints) +
    **instruction name** + small **`CadViewer`** window (instruction's `asset_id`); graceful
    fallback when the asset has no STEP blob.
  - No sidebar entry (out of scope); reachable by URL and from WO-form instruction rows.
- **Backend**: `GET /api/work-instructions/{id}/steps`; steps need a `work_instruction_steps`
  model + service + the same api module.

## Verification

All cargo/npm commands **in the devcontainer** (`docker exec crucible-dev-container sh -c "…"`,
`/workspace` paths — the CLAUDE.md `-c` form is broken):

1. `cargo build && cargo test` (backend) — new/updated tests green.
2. `npm run build` (frontend typecheck; **do not** run `npm run lint` — never configured) and
   `npx vitest run` for `workOrderLanes.test.ts`.
3. Recreate the demo DB (throwaway recipe) so the d019/d020 flip + d034 seed land; run migrations.
4. Live check: `/work-orders` → sidebar shows ASSET-058/059/060; drag one onto **ToDo** →
   Create-WO page (asset greyed); attach a catalog instruction by ID; Approve it; drag the card
   ToDo → Work in Progress succeeds; with a draft attached it 422s and the banner explains.
5. Click an instruction row → `/work-instructions/{id}` → steps list; click a step → detail +
   CadViewer renders the asset's STEP drawing (or clean "—" fallback).
6. Reindex Qdrant after edits (CLAUDE.md):
   `docker compose -f /Users/shuvo/projects/claude-code-indexer/docker-compose.yml up -d --force-recreate qdrant-indexer && docker wait qdrant-code-indexer`.

## Risks / notes

- d019/d020 edits don't touch already-seeded DBs — a recreated DB is required for the flip.
- If ASSET-058/059/060 lack STEP blobs in the d027 catalog, the CAD window falls back to "—"
  (verify in step 5; the WO drawer's `AssetDetailPanel showCadBom` already exercises these assets).
- Attach-after-create is two requests (WO then instructions) — a failed attach leaves a WO with
  zero instructions; the retry path is the edit page (noted, not transactional — house services
  don't wrap transactions).