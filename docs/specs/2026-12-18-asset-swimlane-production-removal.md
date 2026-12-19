# Asset Swimlane: Remove the Production Tab

**Date**: 2026-12-18 · **Status**: approved · **Branch**: `fix/remove-prod-statuses-for-assets`

Amends `2026-12-16-asset-swimlanes-board-design.md` (its Amendment 6).

## Context

Anything past the production handoff is tracked by work orders — instances of
an asset with distinct serial numbers — not by the asset itself. Assets
therefore progress through every status up to **Queued for Production** and no
further; the remaining production statuses (work in progress, non-conformance,
rework, quality tests, completed) will come from a future work-order-statuses
endpoint, not from asset statuses.

**Decision (user-confirmed): remove the Production tab entirely.** The board
shows only Part Design and Order & Serialization. Assets handed off to
production appear as non-draggable mirror cards in the "Queued for Production"
bridge lane at the end of the Order & Serialization tab. The Production
*category* still exists in data — List view, dropdowns, edit form, genealogy —
it simply gets no board tab.

Frontend-only: the backend enum, `statuses_for_category` and
`/api/assets/statuses` are untouched (the DB enum cannot shrink without a
migration, and the endpoint has no frontend consumers — the dropdowns use the
hardcoded constants).

## Seed data — verified, no change

- The current seed is clean: `d20261208_015`, `d20261213_019` and
  `d20261213_020` insert only `order_serialization` (purchased) and
  `part_design` (make) assets — no production-category assets and no post-queue
  statuses anywhere.
- The old-model rows (ASSET-010..014: work_in_progress, non_conformance,
  rework, quality_tests, completed) exist only in
  `m20240101_001_consolidated_schema.rs`'s `SEED_ASSETS` and are deleted at
  runtime by `d20261208_015_seed_rocket_factory.rs` (`OLD_ASSET_CODES`
  ASSET-001..018) on every fresh and existing database — fresh and existing DBs
  already converge to the same clean end state.
- Editing `m001` in place was rejected: zero end-state benefit (the rows are
  deleted either way) and it would drag in the FK chain (`d20250602_005`'s BOMs
  resolve assets by code) for a cosmetic change. No new migration files.

## Changes

### `frontend/src/constants/assetOptions.ts`

- `ASSET_STATUSES`: dropped the five post-queue statuses; the Production block
  is now just `queued_for_production`, with a comment recording why.
- `CATEGORY_STATUS_KEYS.production` → `['queued_for_production']`.
- The "mirrors backend" comments now say the status list is a deliberate
  subset (the backend enum keeps all 14 for legacy tolerance).
- `ASSET_CATEGORIES` unchanged — production stays a valid category.

### `frontend/src/components/AssetBoard.tsx`

- New module constant
  `BOARD_CATEGORIES = ASSET_CATEGORIES.filter((c) => c.key !== 'production')`;
  the tab pills and the persisted-tab lookup (localStorage
  `asset-board-category`) use it, so a stored `'production'` falls back to the
  first board tab instead of rendering a tab-less board.
- Bridge-mirror card title: for the production bridge it now reads "Handed off
  — production is tracked by work orders" (there is no tab to move in); the
  order_serialization bridge keeps naming its tab.
- Panel status label falls back to the raw key for legacy post-queue statuses
  (the List view already does this).
- Docblock and drop-handler comments updated ("lands in that category", "the
  card shows in its new lane"); drop/bridge/mirror logic untouched — a bridge
  drop still PUTs `status: queued_for_production` + `category: production`.

### `frontend/src/utils/swimlanes.test.ts`

- The Other-lane test now uses the production tab's single lane: a
  `queued_for_production` row plus a legacy `work_in_progress` row and a
  missing-statusKey row buckling into Other (2 lanes).
- The last-category test: production is one handoff lane with no bridge.
- Untouched: the order_serialization bridge-mirror test (queued is still
  production's first status), part_design tests, `categoryKeyOf`/`rowMatches`/
  `edgeScrollDir`.

### `frontend/src/utils/genealogySearch.test.ts`

- Unplanned consumer: the genealogy autocomplete suggests enum values from
  `ASSET_STATUSES`, and the `status = ` test expected the cap of 10 (of 14
  statuses). The trimmed vocabulary is 9, so the test now expects all 9 and
  was renamed accordingly. `genealogySearch.ts` itself is unchanged — the
  suggester correctly follows the trimmed vocabulary, and legacy statuses stay
  matchable by typing (the predicate matches raw keys).

### Unchanged (verified)

- `frontend/src/utils/swimlanes.ts` — data-driven; the bridge lookup still
  finds production (now one status) as the next category, so order_serialization's
  bridge is `queued_for_production` automatically.
- `frontend/src/constants/statusColors.ts` — keeps all 14 colors; List-view
  bubbles and the genealogy tree still resolve legacy statusKeys.
- `frontend/src/pages/Assets.tsx` — the status cell already falls back to the
  raw value for unknown keys; the edit form's status dropdown for the Production
  category now offers only Queued for Production (intended).
- Backend — enum, endpoints and the Rust tests asserting 14 statuses stay green.

## Verification

1. `docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm run build && npm test"`
2. Grep sweep: the removed status keys appear in `frontend/src` only in the
   `statusColors.ts` palette and test fixtures (genealogy legacy-tolerance
   cases, the swimlanes Other-lane case); `api.assets.getStatuses` /
   `getStatusesByCategory` have no callers (the `getStatuses()` hits are the
   unrelated XBOM endpoint); `AddAssetWizard.tsx` references none of the
   constants.
3. Reindex Qdrant per CLAUDE.md after the edits.
4. Manual (dev server): exactly 2 tabs; drag a serialized card → Queued for
   Production bridge → non-draggable mirror with the work-orders tooltip; edit
   form: Production → status dropdown shows only Queued for Production; List
   view and genealogy unchanged; a stored `production` tab key falls back to
   Part Design.