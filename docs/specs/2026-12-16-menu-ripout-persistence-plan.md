# Menu restructure, sticky tabs, genealogy focus, Quality/Instructions rip-out — Plan

**Date**: 2026-12-16 · **Status**: implemented · **Branch**: `main` (working tree)

## Status

All five workstreams landed. `cargo check --all-targets` and `npm run build` (tsc + vite,
2232 modules) green; `cargo test` and the reference sweeps verified the backend rip-out.
Frontend sweep leaves only the dead emoji `MODULES` array strings in `App.tsx` (flagged,
inert); backend sweep leaves only the `work_instruction_id` column handling and the
untouched migrations. Manual browser pass outstanding (checklist under Verification).

## Context

Six asks, two scope decisions made with the user before planning:

1. **Assets tabs "sticky"** → clarified: *remember the selection* (List/Swimlanes +
   category tab) across module navigation and hard refresh. Not CSS pinning.
2. **Genealogy focus memory** → clicking an asset row navigates to `/asset/{id}`; coming
   back (browser Back or refresh) must re-focus that row instead of the entry row.
   "I think focus is better than remembering scroll-positions, let the browser do the work."
3. **New "Settings" menu item** with "Units of Measure" nested under it; Settings page
   itself blank for now.
4. **Delete "Quality"** from the left menu → scope expanded by the user: *"both frontend
   and backend, we'll recreate them if needed, but right now its dead code"* — full
   rip-out, both sides.
5. **Delete "Instructions"** from the left menu → same full rip-out (includes
   work-instruction **steps**, part of the same feature).
6. **Nest "Purchase" and "Work Orders" under "Production"** in the menu.

Routing note: `MODULE_SLUGS`/`SLUG_MODULES` in `frontend/src/services/api.ts` only
special-case `bom↔boms`; every other module id resolves by identity, so the new `settings`
module needed **no api.ts routing change**.

## Workstream A — Sidebar restructure + blank Settings page

Files: `frontend/src/components/layout/Sidebar.tsx`, **new**
`frontend/src/pages/Settings.tsx`, `frontend/src/App.tsx`.

- **MODULES array**: removed `unit-of-measures`, `non-conformances`, `work-orders`,
  `purchase-orders`, `work-instructions`; appended `{ id: 'settings', label: 'Settings',
  icon: <Cog /> }` **last** (after Users). Dropped `AlertTriangle`/`BookOpen` from the
  lucide imports once the Quality/Instructions entries were gone.
- **Nested children** (cages block pattern):
  - `settings` → one child "Units of Measure" (Ruler) → `goTo('unit-of-measures')`,
    active when `activeModule === 'unit-of-measures'`.
  - `production-runs` → two children in order: "Purchase" (ShoppingCart) →
    `purchase-orders`, "Work Orders" (ClipboardList) → `work-orders`, each active on its
    own value (wrapped in a fragment — the cages pattern is a single button).
- **Settings.tsx**: blank page — title header only, matching the AssetGenealogy house
  header pattern.
- **App.tsx**: `import Settings from './pages/Settings';` + `case 'settings': return
  <Settings />;`.

## Workstream B — Quality/Instructions removal (frontend)

- **Deleted** `frontend/src/pages/NonConformances.tsx` and
  `frontend/src/pages/WorkInstructions.tsx` (`DataPage` itself stays — many pages use it).
- **App.tsx**: removed the two page imports and two `renderPage` cases. The dead emoji
  `MODULES` array (20-31) was left untouched — inert strings, flagged separately.
- **api.ts**: removed client entries `qualityRecords` and `workInstructions`; removed
  STAT_MODULES entries `non-conformances`, `work-instructions`, **and** `test-data` (its
  url pointed at `/api/quality-control-records`, which was going away; the TestData page
  itself fetches `manufacturingOrders` and stays). `moduleStats` uses `Promise.allSettled`
  and `buildStatCards` slices `STAT_MODULES.slice(0, 4)`, so the Home stat cards auto-
  refilled: the default four are now asset, bom, work-orders, purchase-orders.
- **Home.tsx**: removed the two MODULES card entries; the AI-input placeholder no longer
  advertises the dead feature ("Show me all open work orders" replaced the
  non-conformances example).

## Workstream C — Quality/Instructions removal (backend)

**Deleted files** (9 + 3 tests):

- `backend/src/api/`: `quality_control_records.rs`, `work_instructions.rs`,
  `work_instruction_steps.rs`
- `backend/src/services/`: `quality_control_records_service.rs`, `work_instructions_service.rs`,
  `work_instruction_steps_service.rs`
- `backend/src/models/`: `quality_control_records.rs`, `work_instructions.rs`,
  `work_instruction_steps.rs`
- `backend/tests/services/`: `quality_control_records_service_test.rs`,
  `work_instructions_service_test.rs`, `work_instruction_steps_service_test.rs`

**Registrations removed**: 3 `pub mod` + 3 `.configure(…::config)` in `api/mod.rs`;
3 `pub mod` in `services/mod.rs`; 3 `pub mod` in `models/mod.rs`; 3 `mod` declarations
in `tests/mod.rs`.

**Surgical edits — compile dependencies on the deleted models**:

- `models/products.rs`: deleted Relation variants `WorkInstructions` +
  `QualityControlRecords` (with their `has_many` attrs) and both `impl Related` blocks.
- `models/work_orders.rs`: deleted Relation variant `WorkInstruction` and its
  `impl Related`. **Kept** the `work_instruction_id: Option<i32>` column field — the DB
  column survives.
- `tests/services/products_service_test.rs`: dropped `quality_control_records,
  work_instructions` from the import list and the two `find_related` assertions; comment
  count corrected 7 → 5.
- `tests/services/work_orders_service_test.rs`: dropped `work_instructions` from imports
  and the `find_related` assertion. Every `work_instruction_id: None` line kept.
- `services/work_orders_service.rs`: **no change** — its only matches are column-level
  `work_instruction_id` handling.

**Migrations: untouched — decision, vetoable.**
`m20240101_001_consolidated_schema.rs` creates the three tables via raw SQL + local `Iden`
enums; `m20250101_002_bom_prep_schema.rs` adds QC foreign keys via raw SQL. No migration
imports any deleted model, so the rip-out compiles without migration surgery. Editing
applied migrations buys nothing at runtime and risks fresh-vs-existing DB divergence; the
orphaned tables/enum types/FKs simply sit unused, and `work_orders.work_instruction_id`
stays schema-consistent. If the feature is ever recreated, git history + surviving schema
make it cheap. (Dropping the tables would need a new migration.)

## Workstream D — Assets tabs: remember selection

Persist via **localStorage**, house pattern `sidebar-pinned` (lazy-init + write-through).
Not URL params: `moduleNavigator.navigateTo` compares pathname only and the sidebar
round-trip lands on bare paths; App remounts pages per module (`<div key={activePage}>`).

- `pages/Assets.tsx`: `viewTab` lazy-inits from `localStorage['assets-view-tab']`
  (accepts `'swimlanes'`, else `'list'`); the view-tab bar's onClick writes the key.
- `components/AssetBoard.tsx`: `categoryKey` lazy-inits from
  `localStorage['asset-board-category']`, validated against `ASSET_CATEGORIES` keys
  (invalid/stale → first category); the category tab onClick writes the key.

## Workstream E — Genealogy focus memory

File: `components/AssetGenealogyTree.tsx` (page mode only — `rootId == null`; the widget
usage is untouched).

- **Remember**: `visitAsset(id)` on `TreeState` routes both navigate call sites (whole-row
  onClick, name button). In page mode it writes the clicked asset's id to `sessionStorage`
  under `genealogy-focus:${highlightId}` — per-entry memory; sessionStorage survives Back
  *and* hard refresh in the same tab — then navigates. Widget mode just navigates, as
  before.
- **Restore**: in the forest-load default effect, page mode reads the stored id and
  resolves it with the existing `findGenealogyNode`; if found, `setSelectedUid(restored)`
  instead of the entry's uid. Not found (asset deleted) → falls back to current behavior.
  The entry keeps its highlight ring (`isEntry` styling untouched).
- **Center**: the row-ref attachment generalized from `isEntry` to
  `node.uid === st.selectedUid` — the selected row *is* the restore-or-entry row, so the
  existing `entryRef` callback (which centers inside the tree's own scroll box, never
  `scrollIntoView` — its comment warns that desyncs the fixed app shell) now lands the
  restored row in view. No new state, no new TreeState fields beyond `visitAsset`.
- Overwrite-on-next-click; no clearing. Native scroll restoration can't reach the tree's
  internal scroll container in this SPA, so app-level memory + the existing centering math
  is the mechanism.

No new tests: every workstream is deletion or state plumbing around already-tested
utilities (`genealogy.test.ts`, `swimlanes.test.ts` cover the utils; the new logic is
one-line storage reads/writes plus React effects). Regression coverage is the existing
suites + build typecheck.

## Verification

1. **Backend**: `cargo check --all-targets` green; `cargo test` green (test DBs re-run the
   untouched migrations). Sweeps: `grep -rn "quality_control\|work_instruction"
   backend/src backend/tests` returns only the column-level `work_instruction_id` in the
   work_orders model/service/tests plus the migration files — as intended.
2. **Frontend**: `npm run build` (tsc && vite) green — 2232 modules; only the pre-existing
   >500 kB chunk advisory. Sweep: `grep -rn "NonConformances\|WorkInstructions\|
   quality-control-records\|work-instructions\|non-conformances" frontend/src` returns
   only the dead emoji MODULES strings in App.tsx.
3. **Manual browser pass** (outstanding):
   - Sidebar: Settings last with nested Units of Measure; Production with nested Purchase +
     Work Orders; Quality/Instructions gone; every route opens, Back/Forward work;
     hard-refresh on `/settings` renders the blank page.
   - Assets: pick Swimlanes + a category → go to BOM → back → both selections retained;
     hard refresh → retained.
   - Genealogy: open `/asset-genealogy/{id}` → click a child asset row → browser Back →
     that row is selected and centered; refresh on the genealogy page → same; clicking a
     different row overwrites the memory; the widget (rootId) mode behaves as before.
   - Home: stat cards show only live modules (first four refill automatically);
     Quality/Instructions cards gone.

## Flagged, not done

- DB tables + seeds for the two dead modules remain as orphaned schema (rationale in
  Workstream C). Dropping them needs a new migration — say the word.
- `docs/api/mes_crud_endpoints.md` still documents the removed endpoints; `backend/README.md`
  still lists a stale `/api/quality`. Docs left alone.
- App.tsx's dead emoji MODULES array left untouched — genuinely dead code, separate cleanup.
- `frontend/dist/index.html` is a tracked build artifact that verification builds leave
  modified (asset-hash bumps); gitignored-but-committed quirk, flagged not "fixed".