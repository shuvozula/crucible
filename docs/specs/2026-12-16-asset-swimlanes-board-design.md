# Asset Swimlanes Board — Design

**Date**: 2026-12-16 · **Status**: approved · **Branch**: `feature/asset-jira-board`

## Context

The Asset page (`frontend/src/pages/Assets.tsx`) shows assets only as a DataPage
table. A table answers "what fields does this asset have" but not "where is each
asset in its workflow". This design adds a second view on the same page — a
JIRA sprint-board-style swimlane board: assets as cards grouped into vertical
lanes by status, one tab per category; clicking a card opens a detail side
panel with a link to the full asset page; dragging a card between lanes changes
the asset's status. The base list view stays untouched.

Confirmed structure (user-confirmed):

```
Asset page:  [List]  [Swimlanes]            <- top-level tabs (List = default)
                |         |
                |         +-- [Part Design] [Order & Serialization] [Production]  <- category tabs
                |         +-- board: vertical lanes = that category's statuses (5/3/6)
                |               card = asset | click -> side panel + link to full page
                |               drag -> PUT status
                +-- existing DataPage table, unchanged
```

## Goals

1. **List | Swimlanes tabs** on the Asset page's index view; the list branch
   (DataPage + wizard + detail) is unchanged, tabs hidden behind the
   wizard/detail early returns.
2. **Board per category**: 3 tabs (`ASSET_CATEGORIES`), lanes per
   `statusesForCategory` (part_design 5, order_serialization 3, production 6),
   one card per asset, JIRA look (fixed-width columns, counts, status colors).
3. **Click → side panel**: short read-only asset page (getById details) with
   "Open full asset page →" (`moduleNavigator.navigateTo('/asset/'+id)`).
4. **Drag → status change**: optimistic PUT, revert + error banner on failure.
5. **Zero backend changes, zero new dependencies.**

## Non-goals

- Create-from-board, WIP limits, URL persistence of the tab state.
  Cross-category moves happen only through bridge lanes (amendment 3);
  free-form cross-category drag stays out.
- Touch dragging (see Approaches) and keyboard drag alternatives — the
  accessible path for status changes remains the asset edit form.

**Amendment (same day, post-approval):** the board gained a search box — a
client-side filter over its own rows (asset code or name, case-insensitive,
mirroring the list's search semantics), with a live per-category count on each
tab. Kept local: the board already holds every row, so no server round-trip.

**Amendment 2 (same day):** bridge lanes — `part_design` and
`order_serialization` each gain a trailing lane for the *next* category's first
status (Planned Scheduled / Queued for Production), tagged `bridgeOf` and tinted
with that category's `CATEGORY_MAP` colors so the handoff reads at a glance;
production, being last, gets none. Drops onto a bridge were plain status PUTs
at first; amendment 3 makes them move the category too. The lane strip's
height calc was also corrected (17rem → 14.5rem of shell chrome) after a
screenshot showed a dead band below the lanes.

**Amendment 3 (same day):** a drop onto a bridge lane PUTs the next category
as well (`category: <bridgeOf>`), so the asset really lands in that tab —
e.g. Kitted and Allocated → Queued for Production moves the asset to
Production. No backend change: the handler already parses `category` (absent →
`NotSet`, stored value stands). On success the board folds status + category
back into its local rows, since it fetches once on mount and the next tab must
show the card without a reload. Buy assets cross the bridge too: the backend's
Buy-pairing gate fires only when the request body itself names
`procurement_type` (which a drag never sends), so the create-time pin does not
freeze board cards — status-only drags already behaved this way.

**Amendment 4 (same day):** the bridge lane now *mirrors* the next category's
first lane. A bridge drop changes the card's category, so without the mirror
the card vanished from the tab it was dropped in — a handoff column is expected
to keep it. The lane therefore also collects assets whose category is the
bridge's category and whose status is that first status; a handed-off card
stays at the end of the previous tab until it is moved out of that status in
the next category. Mirrored cards are flagged `crossCategory` and are not
draggable in this tab (moving them belongs to the next tab; a title says so) —
clicking still opens the panel. The mirror necessarily includes the next
category's own first-status assets: nothing in the data marks "was handed
off", and every consistent state has to show somewhere.

**Amendment 5 (same day):** dragging toward either end of the strip now
scrolls it by itself. While a drag pointer sits within the left or right 20%
of the strip's visible width (`edgeScrollDir`, a pure helper returning
-1/0/+1), a requestAnimationFrame loop advances `scrollLeft` 12px/frame in
that direction (~720px/s at 60Hz) so lanes past the viewport come to the
card. The check rides the lanes' bubbling `dragover` events; the drag
ending, the pointer leaving a zone (the middle 60% stops it), or leaving the
strip stops the loop. The direction is re-read every frame, so dragging
across the strip mid-loop flips the scroll without restarting it.

**Amendment 6 (2026-12-18):** the Production tab is gone. Production progress
is tracked by work orders — serial-numbered instances of an asset — not by the
asset itself, so the asset vocabulary ends at the handoff:
`queued_for_production` is the only production status the frontend offers and
the board shows just the Part Design and Order & Serialization tabs
(`BOARD_CATEGORIES` in `AssetBoard.tsx`). Handed-off assets still appear at
the end of the Order & Serialization tab as non-draggable mirror cards in the
Queued for Production bridge lane; their title now reads "production is
tracked by work orders" instead of naming a tab. `swimlanes.ts` needed no
changes — its bridge lookup still finds production as the next category, and
the Production category itself stays valid in data (List view, dropdowns, edit
form). Backend enum, `/api/assets/statuses` and the seed data are untouched:
the old generic seed's post-queue assets (ASSET-010..014) were already deleted
at runtime by `d20261208_015_seed_rocket_factory`. Details:
`docs/specs/2026-12-18-asset-swimlane-production-removal.md`. This amendment
supersedes the earlier "3 category tabs" / "Production's 6 lanes" verification
lines below.

**Amendment 7 (2026-12-18):** the board left the Assets page for a module of
its own. The sidebar gained `Development` (directly above Production) →
`/development` → `Development.tsx`, which renders `<AssetBoard />` bare: no
page header, because the board's own category tabs identify the page and the
lane-strip height math assumes the board is the page's only chrome. `App.tsx`
gained the import + case; module ids resolve by identity, so `api.ts` needed
nothing. The Assets page is now the list alone — the List|Swimlanes `viewTab`
bar, its `assets-view-tab` localStorage key and the board's `onChanged` prop
(its only caller was the tab) are gone, and the strip's height constant was
retuned 14.5rem → 11.8rem (the viewTabs bar's ~43px no longer sits above it).

## Approaches considered (drag mechanics)

| Approach | Trade-off | Verdict |
|---|---|---|
| **Native HTML5 drag events** (draggable cards, `onDragOver`/`onDrop` lanes, `dataTransfer`) | ~40 lines, zero deps; mouse-only | **Chosen** — smallest complete change for a desktop MES |
| `@xyflow/react` (installed, powers CageLotMap) | spatial-graph canvas: a column kanban needs manual layout + disabled pan/zoom; the project already hand-rolled genealogy rows instead of using it | Rejected — wrong shape |
| `@dnd-kit` | smooth + touch, but a new dependency | Rejected for now; the upgrade path if touch ever matters |

Other decisions (mine, correctable):

- **Board self-fetches** `api.assets.getAll()` — the parent list's `items`
  carry its server-side search filter (`onSearch={setSearchQ}`), which must not
  leak into the board.
- **Panel uses `getById`** — list rows lack description/weight/dimensions; one
  call per open keeps the panel a true "short version of the asset page".
- **List is the default tab**; tab state is component-local.

## Current state (verified against the code)

- `Assets.tsx:34-255` — the `Assets` component: state (`items`, `editingAsset`,
  `refreshKey`, `searchQ`, `deepLinkId`), route-sync effect (the route is
  authoritative; `/asset/{id}` opens the detail), wizard/detail early returns
  (`:127-134`), `renderAssetCell` (`:136-217`), and the `DataPage` render
  (`:219-254`, root `p-6 bg-[#18181b]`).
- `handleRowClick` pushes `/asset/${id}`; `handleDelete` bumps `refreshKey` —
  the existing refresh signal the board's `onChanged` reuses.
- `api.assets` (`services/api.ts`): `getAll(q?)`, `getById(id)`,
  `update(id, data)` (PUT JSON); `moduleNavigator` exported from the same
  module (`import { api, moduleNavigator } from '../services/api'`).
- **PUT semantics** (`backend/src/api/assets.rs:451-490`,
  `services/assets_service.rs:71-100`): the handler parses
  `status`/`statusKey` → `AssetStatus::from_str` (unrecognized → `NotSet`);
  every optional field falls back to `NotSet` and the service only applies
  `Set` fields — **except** `asset_code`/`name`, read with
  `unwrap_or("")`. A status-only PUT would blank them, so the drag payload
  always includes both (snake_case keys, as the handler reads them).
- Row shapes: the list endpoint's rows read camelCase in `Assets.tsx`'s cells
  (`statusKey`, `statusShort`, `categoryShort`, `procurementType`,
  `rolledUpCost`); `utils/genealogy.ts`'s `AssetRow` documents the mixed
  conventions ("read both"). `swimlanes.ts` reads `assetCode ?? asset_code`.
- Constants: `ASSET_CATEGORIES`/`ASSET_STATUSES`/`statusesForCategory`/
  `PROCUREMENT_TYPES`/`PROCUREMENT_COLORS` (`constants/assetOptions.ts`),
  `CATEGORY_MAP` (`constants/categoryMap.ts`), `STATUS_COLORS`
  (`constants/statusColors.ts`), `LabelBubble` (`components/LabelBubble.tsx`),
  `formatMoney` (`utils/money.ts` — renders "—" for null).
- Look conventions (genealogy design): panel `#1c1c1f`, surfaces `#27272a`,
  borders `#3f3f46`, violet-400 accent, text `#fafafa`/`#a1a1aa`; explicit
  container heights because `<main>` is the scrollport.

## Design

### `utils/swimlanes.ts` — pure grouping (no React, genealogy.ts pattern)

`buildSwimlanes(assets, categoryKey)` → `SwimLane[]`:
filter rows to the tab's category (normalizing `category` like the list's
Category cell does), then one lane per `statusesForCategory` status **in order,
empty lanes included** (the JIRA look). After the own lanes, one bridge lane —
the next category's first status, tagged `bridgeOf` (amendment 2): own-category
rows carrying that status land there, not in Other, and the lane also mirrors
next-category rows already at that status (flagged `crossCategory`, not
draggable in this tab) so a handed-off card stays until it moves on
(amendment 4). Cards whose `statusKey` is missing or
outside the category's set buckle into a trailing `Other` lane, present only
when non-empty. Each card resolves its fields (`code = assetCode ?? asset_code`,
`cost = rolledUpCost ?? unitCost`) so the component renders, not interprets.
`rowMatches(row, query)` lives here too (amendment): trimmed, lowercased
code-or-name substring test; blank query matches all.

### `components/AssetBoard.tsx` — the board

- **Fetch**: own `api.assets.getAll()` on mount (cancel-guarded, XBomItem's
  deep-link pattern); `loading` spinner + `error` banner reuse DataPage's
  classes. Prop `onChanged()` → parent bumps `refreshKey` so the List tab
  re-fetches after a drag.
- **Category tabs**: `ASSET_CATEGORIES`; the active tab is tinted with its
  `CATEGORY_MAP` color (text/border/bg), inactive tabs are neutral; each label
  carries its live match count under the search filter (amendment).
- **Search** (amendment): one `w-64` input in the tab row (DataPage's input
  classes) filters `rows` into `matches` via `rowMatches`; lanes build from
  `matches`, counts update as you type.
- **Lane strip**: horizontal scroll (`overflow-x-auto`), fixed `w-72` columns
  with their own vertical scroll, explicit `h-[calc(100vh-…)]` (genealogy
  precedent; chrome constant corrected by measurement, amendment 2). Lane
  header: `STATUS_COLORS` dot + label + count; bridge lanes swap dot, border
  and background for the next category's `CATEGORY_MAP` tint. Drop target:
  `onDragOver` preventDefault + violet border highlight, `onDrop` commits.
- **Card**: a real `<button>` (keyboard/screen-reader basics for the click),
  `draggable` — off for `crossCategory` mirror cards, whose title names the
  tab where the asset must be moved (amendment 4) — code + name + cost chip
  (`formatMoney`, hidden when null). Click opens the panel; drag start puts
  the asset id in `dataTransfer`.
- **Drop handler**: same-lane drop is a no-op; `Other` is not a real status
  (nothing to PUT). Otherwise optimistic: override `statusKey` in local
  `moved` state, then
  `api.assets.update(id, { asset_code, name, status: laneKey, category? })` —
  the two identity fields ride along so the handler's `unwrap_or("")` can't
  blank them; a bridge lane adds `category: bridgeOf` (amendment 3), which the
  handler already parses. On success the row's status + category fold back
  into local `rows` and `onChanged()` refreshes the list; on failure the
  override is deleted (card reverts) and the error banner names the failure.
- **Side panel**: fixed right drawer (`w-[28rem]`, `bg-[#18181b]`,
  `border-l border-[#3f3f46]`, z-50) + backdrop; opens on card click, fetches
  `api.assets.getById(id)` (spinner → details, or a short failure note).
  Details: name, category/status/procurement `LabelBubble`s, description,
  rolled-up cost (+ `LowerBoundArrow` when `unpricedCount > 0`, the house
  convention), dimensions, weight, product URL. No vendor row: by-id responses
  carry `vendorId` but not `vendorName`, and resolving it would mean a second
  fetch the "short" panel doesn't justify. Footer:
  "Open full asset page →" → `moduleNavigator.navigateTo('/asset/'+id)`.
  Closes on X / backdrop / Escape.
- `shortcut: native HTML5 drag events — mouse only; @dnd-kit is the upgrade
  path if touch dragging ever matters.` (in the component docblock)

### `pages/Assets.tsx` — the tab wrapper (small diff)

- `viewTab` state (`'list'` default | `'swimlanes'`), with the other useState
  calls; local only, not URL.
- A shared `viewTabs` bar (violet underline on the active tab, `px-6` to match
  DataPage's padding) rendered by both index branches.
- `if (viewTab === 'swimlanes') return <><div>{viewTabs}</div><AssetBoard
  onChanged={() => setRefreshKey(k => k + 1)} /></>` — placed after the
  wizard/detail early returns, so those views never show the bar.
- The list branch wraps the existing `<DataPage>` in the same fragment + bar;
  the DataPage block itself is untouched.
- Import: `import AssetBoard from '../components/AssetBoard';`.

### Edge cases

- Asset whose `category` isn't one of the 3 keys (null/legacy) → appears in no
  board tab; the List view still shows it.
- `statusKey` missing or outside the category's set → trailing "Other" lane
  (shown only when non-empty; drops onto it are ignored).
- Drop on the same lane → no-op. PUT fails → card reverts + error banner.
- Bridge lane mirrors the next category's first status: handed-off cards stay
  at the end of the tab until moved on there, and are not draggable in it
  (amendment 4).
- Board data is its own fetch — the list's search box never filters it.

## Files touched

- **New**: `frontend/src/utils/swimlanes.ts` (pure grouping) +
  `frontend/src/utils/swimlanes.test.ts` (vitest, genealogy.test.ts pattern);
  `frontend/src/components/AssetBoard.tsx` (board + panel).
- **Modified**: `frontend/src/pages/Assets.tsx` (import, `viewTab` state,
  tab bar, swimlanes early return, fragment wrap of the DataPage render).
- **Backend**: none. **Dependencies**: none.

## Implementation outline

1. `swimlanes.ts` + tests first (logic, no UI).
2. `AssetBoard.tsx` (tabs → lanes → cards → drag → panel).
3. `Assets.tsx` wrapper (three small edits).
4. Typecheck + vitest in the devcontainer, reindex per CLAUDE.md, manual pass.

## Verification

- **Unit tests** (vitest): lane order + empty lanes kept; category filter
  (incl. `'Part Design'` normalization); unknown/missing statusKey → trailing
  Other; no Other when all known; snake_case `asset_code` fallback + cost;
  `rowMatches` code/name matching (amendment); bridge lane placement and the
  last category's bridge-freeness (amendment 2); the mirror into the bridge
  lane and its clearing once the asset moves on (amendment 4); the edge
  scroll-zone boundaries (amendment 5).
- **Typecheck**: `docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm run build"`.
- **Tests**: `docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm test"`.
- **Manual** (dev server, `sh -c` form per project rules):
  - List tab renders exactly as before; Swimlanes tab shows the 3 category tabs.
  - Lanes match `statusesForCategory` per category; cards carry code/name/cost;
    colors match the List view's bubbles; Production's 6 lanes scroll horizontally.
  - Click a card → panel with short details; "Open full asset page" lands on
    `/asset/{id}`; Back returns to the board with the tab still on Swimlanes.
  - Drag a card to another lane → status changes, survives refresh, List tab
    reflects it (onChanged → refreshKey); drag back restores it. A bridge-lane
    drop also moves the category: the card appears in the next tab right after
    the drop, without a reload (amendment 3) — and stays at the end of the tab
    it was dropped in until it is moved out of that status in the next tab;
    mirrored cards do not drag there (amendment 4).
  - Production tab (6 lanes): drag a card into the right 20% of the strip →
    the strip scrolls right on its own and the drop still lands on the lane
    under the pointer; move back out of the zone → scrolling stops. Dragging
    into the left 20% scrolls left the same way; crossing the middle stops it
    (amendment 5).
  - With the backend stopped, a drag reverts the card and shows the error banner.
  - One live check that the drag PUT preserves `asset_code`/`name` (the payload
    includes them; verify once against a running backend — throwaway-db recipe
    in project memory `live-api-verification-throwaway-db`).
- Reindex Qdrant after edits per CLAUDE.md. No git commits unless asked.
