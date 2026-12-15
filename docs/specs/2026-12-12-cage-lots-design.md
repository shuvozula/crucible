# Inventory Cages & Editable Lots — Design and Work Plan

**Date:** 2026-12-12 · **Branch:** `feature/seed-inventory-cage-data`
**Status:** Plan approved (v2, after an ultra-mode review pass). **Implemented 2026-12-12 — backend and frontend both shipped inline** (a parallel-agent workflow died before doing any work — both agents failed instantly, 0 tokens, 0 tool calls, platform-side; inline implementation was the reliable path). Backend: migrations 016–018, models, services, APIs, tests — `cargo test` green. Frontend: `Cages.tsx`, the Edit-Lot page, clients/types/nav — `npm run build` (`tsc && vite build`) green. **Remaining: the §7 manual pass.** (2026-12-13: re-verified in the devcontainer — `cargo test` 116 passed / 0 failed, `npm run build` green; this spec amended to match the shipped Step-8 UX, route table, and service/migration naming per user decision.) **Scope adjustment (user, 2026-12-12): ALL data seeding is deferred** — current focus is schema + backend + frontend ("for now, lets focus on the schema stuff and the frontend"); seeding is the next step and gets a plan of its own (decision 6, §9). This document is the single source of truth for continuing the work across sessions; absorb the old session plan file and update the **Status** line here as work progresses. **2026-12-13: the deferred full-rocket seed's session-sized work breakdown lives in the companion [2026-12-13-full-rocket-seed-work-breakdown.md](2026-12-13-full-rocket-seed-work-breakdown.md).** **2026-12-13 (later): the deferred seeding shipped** — the full-rocket dataset + cage seed landed as `d20261213_019`–`_022` per that work breakdown (68 assets / 25 BOMs / 81 BOM items / 41 lots / 3 cages + 9 unassigned cage lots), verified on a throwaway fresh DB (full `up` + `down` round-trip) and against the live API. §9's cage-seed deferral is discharged. **2026-12-13 (evening): the floor-plan editor shipped** — migration `m20261213_023` adds `pos_x`/`pos_y` (INTEGER NULL) to `cages` + `inventory_lots` with a tri-state position-only PUT (absent keeps, explicit null clears to auto-layout, finite number rounds); `/cages` gains a React Flow block view (drag-to-position persists) and the Asset page gains a scoped read-only copy of the plan plus TOTAL/CAGED/NOT-CAGED counts linking to the stock detail page. **2026-12-14: many lot records per cage lot shipped** — `m20261214_024` drops the partial UNIQUE index (single-assignment superseded), `m20261214_026` drops `inventory_items.lot_number` (lot identity lives on the cage lot; registered last in the `Migrator` so the seeds' inserts and d025's number-match run first), `d20261214_025` assigns every ledger item whose (former) number matches a cage lot — including ASSET-030's three `LOT-STM32H7-331` trays — SeaORM relations completed both directions, and `GET /api/inventory-lots/{id}/items` + the Cages page's lot-items popover deep-link rows to `/inventory/{inventory-id}/lots/{item-id}` (§8 amendment). `cargo test` green; `npm run build` green. **Remaining: the manual UI pass (user), now including the block view and the lot-items popover.** **2026-12-14 (later): the cage-map UX touch-ups shipped** — the lot-items popover became a right-side "Assets in Lot" info-window (speech-bubble tail pointing at the lot, px-4 padding); the cage map moved off the Asset page onto the stock-detail page (read-only, in the top row between the item's fields and the Cost panel; the Lots & Containers table stays the record view below); the Asset page's panel is renamed "Inventory" (counts + links only), the right column keeping its stacked order — Cost/BOM card, Genealogy, Inventory; cage-lot nodes are non-draggable and a click — or Enter/Space while focused — on a lot toggles its popover (the search-glass button is gone). `npm run build` green. **2026-12-14 (later still): the stock-detail map panel is removed** — the cage map lives on the Cages page only; the Lots & Containers rows deep-link to `/cages?lot=<cage lot id>&item=<item record id>`, which selects the lot's cage, rings the lot, and opens its items popover with the clicked record tinted; unassigned rows click nowhere. `npm run build` green.

---

## 1. Why — the request and the current state

**The request, in the user's words:**
> "when the edit button is clicked on inventory-item page, please also make the Lots & Containes section editable as well, which takes the user to a Edit-Lot page for this inventory-item. That lot should be assignable from a dropdown. So those LOTs should be coming from table of Inventory-Lot (prolly new model), that contains specific lots from the inventory cage"

**What exists today (verified against the code on this branch):**

| Piece | State |
|---|---|
| `inventory` table (migration `m20261212_016`) | Aggregate stock per asset, 1:1 (`uq_inventory_asset_id`): `quantity`, `quantity_allocated`, `updated_at`. Full CRUD API at `/api/inventory`. |
| `inventory_items` table (same migration) | The per-lot/pallet/reel/bin **ledger**: `asset_id`, `quantity`, `quantity_allocated`, `license_plate_number`, `lot_number`, `serial_number`, `supplier_lot_number`, `manufacture_date`, `expiration_date`, `parent_work_order_id`. Many-to-one with assets. Full **tested** CRUD API at `/api/inventory-items`. |
| Seed `d20261212_017` | 28 lots across the 25 stocked assets; per asset the lots sum exactly to the aggregate quantity (asserted in `tests/services/inventory_items_service_test.rs`). |
| Frontend inventory page | `frontend/src/pages/Inventory.tsx`: DataPage list + detail at `/inventory/{id}` (`InventoryDetail`) with a **read-only** "Lots & Containers" table. In-code comment: lots "are written by receiving and by work orders, neither of which exists yet — the API is live and tested, the UI for it is not." |
| Frontend API client | `api.inventory` has full CRUD; `api.inventoryItems` has **only `getAll`** (`frontend/src/services/api.ts:204-206`). No UI anywhere writes a lot record. |
| "Cage" concept | **Exists nowhere** — not in schema, API, models, docs, or UI. Closest thing: `license_plate_number` ("barcode/RFID on the physical tote, pallet, reel or bin"; seed uses BIN-, PLT-, REEL-, ESD-TRAY- plates). |

So: the lot *ledger* already exists and needs no replacement — what's missing is (a) any write UI for it, and (b) the physical **cage catalog** the assignment dropdown pulls from.

## 2. Confirmed decisions (user, via Q&A on 2026-12-12)

1. **Link model** — new `cages` + `inventory_lots` tables; `inventory_items` stays the single lot ledger and gains a nullable `inventory_lot_id` FK. Rejected alternatives: superseding `inventory_items` (rewrites seed/API/tests/UI) and assigning cage lots directly to `inventory` rows (two parallel lot lists = drift).
2. **Seed + minimal cage/lots UI** — a seed migration makes the dropdown usable on day one, plus a small CRUD surface for cages and cage lots. Rejected: seed-only (no real data entry) and create-on-assign (cages are shared across items; creating them buried inside one item's edit flow is awkward).
3. **The Edit-Lot page does both** — full lot-record management (add/edit/delete) *and* dropdown assignment of cage lots.
4. **Cages nests under Inventory in the sidebar** (user touch-up; the Genealogy-under-Assets precedent), but keeps its own top-level `/cages` route — a `/inventory/cages` path would collide with the `/inventory/{id}` parse.
5. **Routes properly defined in React** (user touch-up) — this app has no react-router; every route must resolve via click, browser Back/forward, and pasted URL (see §6).
6. **Seeding deferred (user, 2026-12-12):** no seed migrations in the current work. The next step is "data seeding done properly this time" — the deferred cage/lots seed (d019) folds into a much larger full-rocket reseed that requires a plan of its own (requirements captured in §9). The cage catalog therefore starts **empty**: the Cages page is its creation path.

**v2 changes from the ultra review pass (deliberate — do not "restore"):**

- **CUT — seed pre-assignment.** v1 pre-linked unambiguous `(asset_code, lot_number)` pairs into existing lot records so cage links showed on first paint. Cut as demo polish with fiddly SQL and an edge case (ASSET-030's three trays all share `LOT-STM32H7-331`). Seeded cage lots all start **unassigned**; the first assignment happens through the Edit-Lot dropdown — the feature demos itself on first use, not first paint.
- **ADDED — partial UNIQUE index on `inventory_items.inventory_lot_id`.** An API-level 422 check cannot stop concurrent double-assignment (migration `m20261212_016`'s own docs make this exact point about `serial_number`). The index enforces the single-assignment invariant at the DB level.

## 3. Data model

### `cages`
- `id` SERIAL PK
- `code` VARCHAR(64) NOT NULL UNIQUE — e.g. `CAGE-A1`
- `name` VARCHAR(255) NOT NULL
- `pos_x` / `pos_y` INTEGER NULL (`m20261213_023`) — floor-plan canvas position; NULL = auto-layout
- `created_at` / `updated_at` TIMESTAMP NOT NULL DEFAULT NOW()

### `inventory_lots`
- `id` SERIAL PK
- `cage_id` INTEGER NOT NULL → `cages(id)` ON DELETE CASCADE (no ON UPDATE — SERIAL PKs never change; m018 omits it)
- `lot_number` VARCHAR(128) NOT NULL
- `pos_x` / `pos_y` INTEGER NULL (`m20261213_023`) — position relative to the parent cage; NULL = auto-layout
- UNIQUE (`cage_id`, `lot_number`)
- `created_at` / `updated_at` TIMESTAMP NOT NULL DEFAULT NOW()
- **No quantity/date columns.** Counts and shelf life live solely in `inventory_items`; a cage lot is physical identity + location, so the two tables can never disagree about quantity.

### `inventory_items` extension
- `inventory_lot_id` INTEGER NULL → `inventory_lots(id)` ON DELETE SET NULL (ON UPDATE omitted — same rationale as the cages FK). Deleting a cage lot clears the assignment; the ledger row (its quantities) survives. Deleting a cage cascades to its lots, which nulls their assignments.
- `CREATE UNIQUE INDEX ... ON inventory_items (inventory_lot_id) WHERE inventory_lot_id IS NOT NULL` — Postgres treats NULLs as distinct, so any number of unassigned rows coexist; the index is what stops two rows claiming one cage lot under concurrent writes.
- **Invariant: one cage lot → at most one `inventory_items` record.** The API answers a readable 422; the index makes it race-proof.

**No ENUM columns anywhere** — SeaORM 2.x enum inserts are broken (project memory `pg-enum-type-cast-fix`). VARCHAR/INTEGER only.

## 4. Wire contract (exact — frontend and backend must agree)

All handlers return `Ok(HttpResponse)` with a `{status: "success"|"error", data|message}` envelope — never an actix `Err` (it becomes a bare 500 with no message). Readable 422s instead of raw driver errors (house pattern: `validate_parent_work_order` / `check_serial_free` in `backend/src/api/inventory_items.rs:145-165`).

| Route | Body / row shape | Errors |
|---|---|---|
| `GET /api/cages` | `[{id, code, name, pos_x, pos_y, created_at, updated_at}]` — `pos_x`/`pos_y` number\|null | — |
| `POST /api/cages` | `{code, name}` → 201 `{status, data}` | duplicate code → 422 |
| `GET /api/cages/{id}` | `{status, data}` | unknown → 404 |
| `PUT /api/cages/{id}` | `{code?, name?, pos_x?, pos_y?}` → 200 — position-only `{pos_x, pos_y}` is the drag-save contract; pos fields are tri-state (absent keeps, explicit null clears to auto-layout, finite number rounds to i32) | duplicate code → 422; bad pos → 422; unknown → 404 |
| `DELETE /api/cages/{id}` | 200 `{status, message}` | unknown → 404. Lots cascade; assignments null. |
| `GET /api/inventory-lots` | `[{id, cage_id, cage_code, cage_name, lot_number, pos_x, pos_y, created_at, updated_at}]` — cage join via a map, exact shape of `asset_map` in `api/inventory_items.rs:36-42` | — |
| `POST /api/inventory-lots` | `{cage_id, lot_number}` → 201 | unknown cage → 422; duplicate `(cage_id, lot_number)` → 422 |
| `GET/PUT/DELETE /api/inventory-lots/{id}` | PUT may move a lot between cages (re-validate uniqueness excluding self); same tri-state `pos_x`/`pos_y` as cages (position-only PUT = drag-save) | 422/404 as above |
| `/api/inventory-items` (existing) | rows gain `inventory_lot_id` (number\|null) in `to_json`; create/update accept it | unknown lot → 422; lot already assigned to a **different** record → 422 `"Cage lot N is already assigned to lot record M."`; null/absent on PUT → unassign (absent-means-null house semantics); PUT still requires `quantity` + `quantity_allocated`; `asset_id` stays immutable |

## 5. Work breakdown — build order

### Step 1 — Migrations (schema only — **seeding deferred**, decision 6)
- **`backend/src/migration/m20261212_018_cages_inventory_lots.rs`** — copy `m20261212_016_inventory.rs` exactly: `exec_raw_sql` (re-exported from `migration/mod.rs`), `CREATE TABLE IF NOT EXISTS`, `DO $$ ... pg_constraint` guards for the ALTER/FKs (ADD CONSTRAINT has no IF NOT EXISTS), `CREATE UNIQUE INDEX IF NOT EXISTS` for the partial index; the `(cage_id, lot_number)` pair ships as a table UNIQUE constraint inside the `DO $$` guard (equivalent).
- Register in `backend/src/migration/mod.rs`: `mod` declaration + the `Migrator` schema list (schema migrations run before data migrations regardless of number).
- ~~`d20261212_019_seed_cages.rs`~~ — **deferred to the seeding step** (decision 6 / §9), where it folds into the full-rocket reseed so cage-lot numbers stay coherent with the new dataset. When written, follow `d20261212_017_seed_inventory.rs` discipline: enumerate, resolve by code / lot number (never hardcoded ids), `ON CONFLICT DO NOTHING`, idempotent. Until then the catalog is **empty** — the Cages page (§Step 7) is its creation path, and the Edit-Lot dropdown fills as cages/lots get created.

### Step 2 — Models
- New `backend/src/models/cages.rs` + `inventory_lots.rs` — `DeriveEntityModel` mirroring `models/inventory.rs`; register in `backend/src/models/mod.rs`.
- Extend `backend/src/models/inventory_items.rs`: `inventory_lot_id: Option<i32>` + `belongs_to` `Relation::InventoryLot` + `Related` impl (copy the `ParentWorkOrder` relation shape in that file, ~lines 61-73). **Adding a Model field means every `ActiveModel` literal must set it** — the compiler finds them all (api create/update, test fixtures).

### Step 3 — Services
- `backend/src/services/cage_service.rs` — `get_all_cages`, `get_cage_by_id`, `find_cage_by_code`, create/update/delete (mirror `inventory_service.rs`).
- `backend/src/services/inventory_lot_service.rs` — `get_all_inventory_lots`, `get_inventory_lot_by_id`, `find_inventory_lot_by_cage` (point lookup backing the duplicate-pair 422; the Cages detail filters the full list client-side — no per-cage server fn), create/update/delete, plus `find_inventory_item_by_lot(db, lot_id)` (backs the double-assignment 422). Register both in `backend/src/services/mod.rs`.

### Step 4 — API
- New `backend/src/api/cages.rs` + `api/inventory_lots.rs` — the five routes each from §4; register both in `backend/src/api/mod.rs` (`pub mod` + `.configure`).
- Extend `backend/src/api/inventory_items.rs`: `LotInput`/`parse_lot` reads `inventory_lot_id` (~line 70); `to_json` emits it (~line 45); create & update validate existence + single-assignment.

### Step 5 — Backend tests
Harness: the `test_db` fixture boots a fresh migrated Postgres per test (`backend/tests/common/db_fixture.rs`) — migrations run inside every test, proving schema + seed end-to-end. Fat tests are the house style (each pays a container boot + the whole migration chain).
- **New** `tests/api/cages_api_test.rs` + `tests/api/inventory_lots_api_test.rs` — all five methods reachable (the route-shadowing 405 bug class is documented at the top of `tests/api/inventory_items_api_test.rs`); 422s: duplicate cage code, unknown `cage_id`, duplicate `(cage_id, lot_number)`. Register in `backend/tests/mod.rs`.
- **Extend** `tests/api/inventory_items_api_test.rs`: assign on create; reassign + clear via PUT; 422 unknown lot; 422 double-assignment.
- **Deferred with seeding** (decision 6): extend the seeded-floor test in `tests/services/inventory_items_service_test.rs` (~lines 181-220) once a cage/lots seed exists — seeded cage lots unassigned, lots-sum-to-on-hand still holds.

### Step 6 — Frontend clients + types
- `frontend/src/services/api.ts`: `cages` + `inventoryLots` clients (`getAll`/`create`/`update`/`delete`, mirroring `api.inventory` at lines 186-203); extend `inventoryItems` with `create`/`update`/`delete`.
- `frontend/src/types/index.ts`: `Cage` + `InventoryLot` interfaces (two pages consume them).

### Step 7 — Cages page + navigation
- **New `frontend/src/pages/Cages.tsx`**: DataPage list (code, name, lot count computed client-side from `inventoryLots.getAll()`); row click → `/cages/{id}` detail listing that cage's inventory lots with add/edit/delete (inline row forms; `useDialog` confirm on delete; the cage-delete confirm states its lots go with it). Parse the sub-id from `window.location.pathname` (precedent: `readInventoryId`, `Inventory.tsx:68-75`); subscribe to `popstate` + `moduleNavigator.subscribe` (the contract at `Inventory.tsx:113-123`) so click, Back/forward, and pasted URLs all resolve; the Back button leaves `/cages/{id}` the way `Assets.handleBack` does.
- `frontend/src/App.tsx`: one import + `case 'cages'` (lines 53-69). `moduleFromPath` passes unknown slugs through (`api.ts:271-275`: `SLUG_MODULES[seg] ?? seg`) — no slug-map entry needed.
- `frontend/src/components/layout/Sidebar.tsx`: nest under Inventory by copying the Genealogy-under-Assets child block (the `{mod.id === 'asset' && …}` fragment, ~lines 84-98): render when `mod.id === 'inventory'`, `goTo('cages')`, `pl-10` indent when pinned, active styling on `activeModule === 'cages'`, lucide `Warehouse` icon (lucide-react already imported). **No top-level MODULES row.**

### Step 8 — Lot editing (in `frontend/src/pages/Inventory.tsx`) — **shipped shape** (amended 2026-12-13, user decision: accept the shipped UX; the v2 always-visible-button + inline-`EditLots`-view plan was superseded during implementation)
- Lot writes gate behind the detail page's existing **Edit** toggle — the same gate the BOM page puts on its items (in-code comment at the Lots & Containers section). While editing: a row click opens the lot's page, an "Add Lot" button appears, and a Delete row action shows.
- Route parser: `/inventory/{id}/lots/{key}` — `key` is `'new'` or a lot id (extends the `readInventoryId` pattern).
- **New `LotItem` page** (co-located in Inventory.tsx like `InventoryDetail`; XBomItemForm shape): read-only `DetailRow` grid → Edit button → form (qty, allocated, plate, lot number, serial, supplier lot, mfg/expiry via `dayOnly`, cage-lot picker); `'new'` opens the create form with `asset_id` fixed to the row's asset; Update saves and stays; back/forward between lots re-targets in place; Delete with `useDialog` confirm ("Its cage-lot assignment is freed with it.").
- **Cage-lot picker = house `SearchSelect`** (`frontend/src/components/SearchSelect.tsx`): `fetchQuery` wraps `inventoryLots.getAll()` and narrows **client-side** to *unassigned-elsewhere ∪ this row's current pick* (assigned-set derived from `inventoryItems.getAll()` — same client-side-narrowing pattern as the lots filter at `Inventory.tsx:129-143`; the table is ~28 rows); label = `lot_number`, sublabel = cage code; `selectedLabel` + `onClear` show the current assignment and allow unassigning.
- `LotRow` interface gains `inventory_lot_id: number | null`; the **read-only** Lots & Containers table gains the same "Cage Lot" column (map id → `"CAGE-XX · LOT-YY"` from the fetched inventory-lots list; `renderValue` for null) so assignments are visible without entering edit mode.

### Step 9 — Verification
See §7. Then update the **Status** line of this document.

## 6. Routing spec (no react-router in this app)

`App.tsx` switches on the first path segment; `moduleFromPath(path)` = `SLUG_MODULES[firstSeg] ?? firstSeg` (`api.ts:271-275`). `navigateTo(path)` pushStates and notifies subscribers with the new module; `navigate(moduleId)` maps through `MODULE_SLUGS ?? moduleId`. `react-router-dom` is declared in package.json but **unused — do not add it**.

Five routes, each resolving three ways (click, browser Back/forward via `popstate` + `moduleNavigator.subscribe`, pasted URL):

| Route | Resolution |
|---|---|
| `/cages` | App `case 'cages'` → `Cages.tsx` list |
| `/cages/{id}` | same case; `Cages.tsx` parses `seg[1]` + subscribes |
| `/inventory/{id}` | App `case 'inventory'` → `InventoryDetail` |
| `/inventory/{id}/lots/{key}` | same case; `Inventory.tsx` parses `key` (`'new'` or a lot id) → the `LotItem` page (read-only → Edit → Update; `'new'` opens the create form; an unknown numeric key conflates with `'new'`, matching `/boms/{id}/items/{unknown}`) |

## 7. Verification

**All cargo/npm commands run in the devcontainer.** CLAUDE.md's `docker exec crucible-dev-container -c "..."` form is **broken** (project memory `devcontainer-exec-syntax`) — use `sh -c` with `/workspace` paths:

```
docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo build && cargo test"
docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm run build"
```

- `npm run build` typechecks. Do **not** run `npm run lint` — no ESLint config exists (project memory `frontend-lint-never-configured`).
- After file changes, reindex Qdrant (CLAUDE.md): `docker compose -f /Users/shuvo/projects/claude-code-indexer/docker-compose.yml up -d --force-recreate qdrant-indexer && docker wait qdrant-code-indexer`.
- Gate hooks block Read/Bash until `mcp__qdrant__qdrant-find` has been queried (and until a reindex when files changed) — query first, then read. New files aren't in the index until the next reindex.

**Manual pass:**
1. `/cages` → create a cage + a few cage lots (the cage catalog starts empty until seeding — decision 6; the stock rows' own lot records already exist from d017). Then open a stocked row (e.g. ASSET-023 counterscrews) → Edit → add a lot ("Add Lot"), row-click one to open its page, edit it, assign a cage lot from the dropdown, clear it, attempt a double-assignment (expect the readable 422).
2. Delete a lot → its assignment nulls; the row survives.
3. `/cages` → create a cage, add its lots, delete the cage (lots + assignments cascade; confirm dialog says so).
4. Sidebar: Cages renders nested under Inventory; all five routes (§6) resolve via click, Back/forward, and pasted URL.
5. Seed floor: per-asset lots still sum to on-hand (test asserts).

## 8. Open items — user-confirmed vs. judgment calls

**User-confirmed:** §2 decisions 1-5, and the v2 cut/add.

**Judgment calls inside the approved plan** (flagged, not objected to — revisit only if the user raises them):
- **Entry point:** *resolved 2026-12-13 — shipped as the variant this note anticipated:* lot writes gate behind the detail Edit toggle (which also unlocks Add/Delete lot + row navigation), each lot on its own `/inventory/{id}/lots/{key}` page. The v2 always-visible "Edit Lots" button + inline `EditLots` view was superseded during implementation (user decision: accept shipped UX).
- **`GET /{id}` routes on both new modules** have no callers yet — kept for house consistency (every module registers five routes; their test docs emphasize proving all methods reachable).
- **Minimal field sets** (§3): no description/notes on cages, no quantity/dates on cage lots.
- **SearchSelect over a native `<select>`** — the house picker; needed for the `selectedLabel`/`onClear` (show-current / unassign) semantics.

**2026-12-14 amendment — many lot records per cage lot** (user: "make sure the FKs between inventory_lot and cages need to be specified correctly. There's no Relation setup at the moment between those models. Also remove inventory_items.lot_number. there's already inventory_lot.lot_number."). This supersedes the §3 single-assignment invariant, the §2 v2 partial-UNIQUE-index add, §4's double-assignment 422 row, and §7 manual-pass step 1's double-assignment expectation:

- **`m20261214_024`** drops `uq_inventory_items_inventory_lot_id`: any number of lot records may share one cage lot. The API's conflict 422 is gone; the unknown-lot existence 422 stays.
- **`m20261214_026`** drops `inventory_items.lot_number`: lot identity lives on the cage lot's own `lot_number`, and the ledger links through `inventory_lot_id` alone (`supplier_lot_number` is a different field and stays). Registered **last** in the `Migrator` — the seeds insert the column and d025 matches on it, so the drop must run after the data migrations.
- **`d20261214_025`** seeds the bridge: every ledger item is assigned to the cage lot its **asset** is mapped to (`MIN(lot.id)` tie-break). The join key is `assets.asset_code`, not the item's own lot number — a bin holds several part numbers, and an item's `lot_number` is the vendor's batch, one per receipt. ASSET-030's three serialized trays land in the one bin the rest of their part does, the exact case the v2 cut used to skip, so §9's "cut by the ultra pass" pre-assignment is discharged.
- **SeaORM relations** completed both directions — `cages` has_many `inventory_lots`, `inventory_lots` has_many `inventory_items`; the DB foreign keys already existed (m018).
- **New route `GET /api/inventory-lots/{id}/items`**: the lot records sitting in one cage lot, asset-enriched, the same row shape as `GET /api/inventory-items` — the Cages page's lot-items popover reads it.

## 9. Follow-up / deferred work (cut or out of scope — not forgotten)

**Deferred by the user 2026-12-12 — the next step after schema + frontend, and it needs a plan of its own:**

→ **Session-sized work breakdown: [2026-12-13-full-rocket-seed-work-breakdown.md](2026-12-13-full-rocket-seed-work-breakdown.md) (added 2026-12-13).**

- ***Data seeding done properly* — the full-rocket dataset.** Requirements, in the user's words: "a lot more assets need to be added, eg: first-stage and then rocket-engine and engine frames, etc. I want to be able to seed all the data for a full rocket, for a turbo-pump fuel-injected rocket-engine, developed inhouse as well." That is: a complete rocket — first stage, a turbo-pump fuel-injected rocket engine developed in-house, engine frames, and the rest of the stack — superseding/extending the current seed migrations (`d20261208_015_seed_rocket_factory`, `d20261212_017_seed_inventory`).
- ***The cage/lots seed (d019) folds into that effort*** so seeded cage lots carry lot numbers coherent with the new rocket dataset. Original d019 spec, for when it is written: ~3 cages (e.g. `CAGE-A1`, `CAGE-A2`, `CAGE-B1`) + ~8-10 lots reusing planted lot numbers, all unassigned; the ultra-pass cut on pre-assignment still applies unless the user asks for it. **Superseded 2026-12-14** — see the §8 amendment: shipped `d20261213_022` seeds **4 cages + 12 bins** (a bin is a physical container that holds several part numbers, not one tray per lot number `d017`/`d021` plant), and `d20261214_025` assigns all 41 ledger rows by asset code, so the "all unassigned" spec and the pre-assignment cut below are both discharged.

**Cut by the ultra pass:**
- *Seed pre-assignment of cage lots.* If first-paint demo links are ever wanted: a new d-migration with an `UPDATE` matching unambiguous `(asset_code, lot_number)` pairs, skipping ASSET-030's three `LOT-STM32H7-331` trays. The partial UNIQUE index (§3) makes sloppy pre-assignment fail loudly at migration time — by design.

**Out of scope (user-approved):**
- Work-order-driven reservations — `quantity_allocated` stays manual; both migration docs note work orders will increment it later.
- Cage locations/zones/aisles, cage-lot move history, bulk import.
- Any change to the quantity Edit flow or the inventory list columns.
- Receiving / work-order screens that write lots — the Edit-Lot page is the first writer; the read-only-section comment envisions the others.

**Natural next steps after this feature** (not committed to):
- Work orders consuming `inventory_items` (the reservation flow; the schema already stores `quantity_allocated`).
- Cage-aware put-away/pick UI once cages prove themselves in use.

## 10. Environment gotchas (read before implementing)

- Devcontainer command form + `/workspace` paths (§7).
- No PostgreSQL ENUM columns; SeaORM 2.x (`pg-enum-type-cast-fix`).
- Migration numbering: **018** (schema, `m*`) is used by `m20261212_018_cages_inventory_lots`; next free is **019** (seed, `d*` — the deferred cage seed, §9); schema-before-data ordering is enforced by the `Migrator` list order in `migration/mod.rs`, not by the numbers.
- Adding a field to a SeaORM `Model` breaks every `ActiveModel` literal until updated — the compiler finds them.
- House API style: `Ok(HttpResponse)` + `{status, message}` envelope; readable 422s; label joins via maps (`asset_map`/cage-map shape); client-side narrowing for small tables.
- House frontend style: DataPage for lists, SearchSelect for pickers, `useDialog` for confirms, `dayOnly` for dates, `renderValue` for nulls, `inputClass`/`labelClass`/`DetailRow` shared in Inventory.tsx; dark-violet palette (panels `#1c1c1f`, borders `#27272a`/`#3f3f46`, violet-400 accent, text `#fafafa`/`#a1a1aa`).
- Tests: rstest + testcontainers Postgres per test; fat tests preferred.
- Qdrant gate hooks (§7).
- **Workflow subagent infrastructure died on 2026-12-12** (both implementer agents failed instantly: 0 tokens, 0 tool calls; journal at `/Users/shuvo/.claude/projects/-Users-shuvo-projects-crucible/ad34daf5-14db-4eaa-b756-05fbdf2a8512/subagents/workflows/wf_68feb530-deb/journal.jsonl`). Inline implementation is the reliable path; if orchestrating agents again, verify one trivial agent survives before fanning out.
