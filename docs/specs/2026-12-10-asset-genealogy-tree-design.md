# Asset-Genealogy Tree — Design & Plan

> **Amendment 3 (2026-12-10, post-approval, user-directed):** the Status/Category
> emoji glyphs became `LabelBubble` bubbles (shared with the Assets table, whose
> Status/Category/Procurement columns adopted them too): a short label with the
> full text in the tooltip, colored from `STATUS_COLORS` / `CATEGORY_MAP`;
> Procurement bubbles carry per-key accents (`PROCUREMENT_COLORS` — cyan/pink/
> violet), vendor name still winning its tooltip. Short labels are **backend-owned** to prevent
> drift: `status_short()` / `category_short()` in `models/assets.rs` (user-directed
> map, first-word fallback otherwise) ride the `GET /api/assets` list rows as
> `statusShort` / `categoryShort`; the frontend holds no mapping. This supersedes
> Amendment 2's "emoji glyphs" and its "no backend changes" note (the forest walk
> itself still needs none). The full page also dropped its "Back to Asset"
> button; the header is just the page title ("Genealogy") — entry navigation
> stays via row clicks and the widget's header link. Page metadata columns run
> Procurement | Category | Status (user-directed reorder).

> **Amendment 2 (2026-12-10, post-approval, user-directed):** tree-table conversion.
> Rows became a flat CSS-grid table — a `visibleRows` flatten replaced the nested-`ul`
> collapse, so every row shares one grid template and a collapsed level hides whole
> rows. A sticky dim header (no vertical rules, `#27272a`/50 row separators) carries
> metadata columns: Status + Category (emoji glyphs, full text in the tooltip),
> Procurement (vendor name in tooltip), Version (label via `/api/asset-versions`),
> Items (own-BOM `item_count`), and the XBomItem-mirrored price pair — Unit Price
> (lime `#a3e635`, per-asset roll-up) and Total Price (green `#34d399`, roll-up ×
> edge qty; roots show `—`). The `×N` quantity cell is unchanged. This reverses the
> "no cost chips on nodes" non-goal. The Edit-Asset widget keeps a trimmed grid
> (Asset | Unit Price | Total Price | BOM); the full page carries all columns. No
> backend changes — vendors/versions ride the existing bulk endpoints, and asset
> list keys are read camel/snake defensively.

> **Amendment (2026-12-10, post-approval, user-directed):** the surface changed —
> a left-aligned, expand/collapse DOM file tree replaced the free-drag React Flow
> graph (`@xyflow/react` uninstalled; hand-rolled rows, no library). The
> Edit-Asset right column is now `[Rolled-up Cost | BOM panel]` side-by-side with
> the Genealogy panel spanning below both. The assembler keeps
> `buildGenealogyForest`/`findGenealogyNode`; the depth-trim helper was removed
> (collapse toggles supersede trimming). Everything below is the original
> approved record.

> On approval, this document is saved verbatim as
> `docs/specs/2026-12-10-asset-genealogy-tree-design.md` (project convention:
> `docs/specs/YYYY-MM-DD-<topic>-design.md`), then implemented per §Implementation.
> **Library is settled in this final plan: React Flow** (top of the §Library
> shortlist ranking). Approving confirms it — say "G6 instead" at approval if
> you want the literal-canvas option instead.

Date: 2026-12-10 · Status: final — ready for approval · Branch: `feature/add-part-geneology`

## Intent and why

The 2026-12-08 seed spec queued this work: the seed data (two top-level product
trees) and BOM cost roll-ups were built as "the foundation for a future
parts-genealogy (BOM tree) UI… groundwork now, tree next". The 2026-12-09 cost
spec anticipated it: the tree UI "would re-serve per-BOM roll-ups from the same
walk". You want the entire asset dataset visualized as an interactive, freely
draggable tree of assets — file-tree feel, but nicer — where clicking a node
takes you to that asset, with room reserved for future artifacts (drawings,
docs).

## Goals

1. **Full-page forest** at `/asset-genealogy/{id}`: every asset in the dataset;
   the entry asset highlighted and centered; click a node → highlight; click its
   name → navigate to `/asset/{id}`.
2. **Edit-Asset widget** below the "Rolled-up Cost" aside (right column): the
   subtree rooted at the current asset (your confirmed choice), depth-limited
   preview; clicking a node name goes directly to the asset; a header link opens
   the full tree focused on this asset.
3. **One tree component, two mounts.** Asset-card nodes, `×quantity` edge
   labels, free node dragging, pan/zoom, themed to the app's dark-violet UI.
4. **Artifact room**: the node model reserves a `kind: 'artifact'` union member
   (drawing/doc) with a render path — frontend-only; no new backend table now.
5. **Zero backend changes**: the forest assembles client-side from three
   existing bulk endpoints.

## Non-goals

- No as-built traceability (production runs, POs, quality records).
- No artifact storage/upload — `assets.cad_drawing` stays the only existing
  artifact; future artifact nodes link to `GET /api/assets/{id}/drawing` or a
  new table when that day comes.
- No drag-position persistence (component state only, session-scoped).
- No cost chips on nodes (the asset list/panel already carry `rolledUpCost`).
- No sidebar nav entry — click-through detail page, precedent: AddAssetWizard,
  XBomItem.
- No UOM codes on edges (quantity only).

## Confirmed decisions (you)

| Question | Decision |
|---|---|
| Widget scope | **Subtree below the asset** — roots at the current asset, children then grandchildren |
| Surface tech | **Interactive drawing surface; DOM/SVG acceptable** — React Flow stays in the running |
| Library choice | **React Flow (@xyflow/react)** — my pick from the shortlist below; approve to confirm, or override |
| d3 | Excluded — too elemental |

## Current state (all verified against the code)

- **The graph is a forest with cycles and diamonds, not a tree.** An asset owns
  at most one BOM (`uq_xboms_asset_id`), but `xbom_items.component_asset_id` is
  nullable with **no uniqueness** — an asset can sit in many BOMs, and A-owns-B /
  B-contains-A cycles are possible (the BOM edit UI can create them).
  `rolled_up_costs()` already walks this safely — path-local visited list, cycle
  cut at (0,0), `backend/src/services/xboms_service.rs:211-250`. The UI walk must
  mirror it. **This is the feature's biggest correctness risk: naive recursion
  hangs the browser on cyclic data.**
- **Data — three bulk endpoints, no N+1, no new backend code:**
  `GET /api/assets` (camelCase rows incl. `hasBom`-driven icon data,
  `rolledUpCost`/`unpricedCount`, `statusKey`; `backend/src/api/assets.rs:61-160`),
  `GET /api/xboms` (snake_case enrichment: `item_count`, `rolled_up_cost`,
  `asset_name`/`asset_code`; frontend type `XbomRow`), `GET /api/xbom-items`
  (ALL items in one call — `XBomItem.tsx:431-449` already fetches the whole table).
  Frontend client methods in use: `api.assets.getAll()`, `api.xboms.getAll()`,
  `api.xbomItems.getAll()` (`frontend/src/services/api.ts`).
- **Scale**: ~29 purchased assets (ASSET-019…) + in-house trees; two top-level
  roots (Rocket Upper Stage — ASSET-048; Factory Floor Control Station); depth
  ~3–4 → **~45–55 nodes total**. Any candidate library handles this comfortably.
- **Widget insertion point**: `frontend/src/pages/Assets.tsx:905-910` — right
  column `<div className="space-y-6">`, first child is the "Rolled-up Cost"
  `<aside>`; the widget is its next sibling. Precedent: BomPanel
  (`Assets.tsx:301-340`).
- **Routing — there is no router**: `App.tsx` switches on the first path segment
  (`moduleFromPath`, `api.ts:249-253`). `/asset-genealogy/{id}` = one import +
  one case; the page parses its id from `window.location.pathname` (precedents:
  `Assets.tsx:91-95`, `XBomItem.tsx` parseBomRoute). Quirk to respect:
  `navigateTo` compares pathname only (`api.ts:241-288`) → use path segments,
  never query-string-only changes.
- **A where-used primitive already exists**: the violet BOM icon on asset rows
  opens `/boms?asset_id=N` (`BOMManagement.tsx:31-37`; backend `bom_map`/`hasBom`,
  `assets.rs:61-100`). The genealogy tree is the natural fulfilment of that
  older request (`docs/lots-of-little-fixes.md:9`).
- **No graph library is installed** (React 18.3.1; `react-router-dom` declared
  but unused). `MainLayout` is `h-screen overflow-hidden` with
  `<main className="flex-1 overflow-auto">` → the surface needs an explicit
  height and internal pan/zoom or the page scrollbar fights node dragging. The
  widget column is ~half width → compact.
- **`docs/architecture.md:26-32` is stale** (claims React Router/MUI/Recharts/
  Axios — all false). Nobody should pick a library based on it.
- **Artifacts**: nothing exists backend-side except `assets.cad_drawing` (1:1
  blob, serde-skipped; `GET /api/assets/{id}/drawing`,
  `assets_service.rs:151-166`).

## Library shortlist (pick: React Flow — links verified resolving 2026-12-10)

Some demos render client-side; open them in a browser to judge looks.

| | React Flow | AntV G6 v5 | Cytoscape.js | vis-network | GoJS |
|---|---|---|---|---|---|
| License | MIT | MIT | MIT | Apache-2.0 OR MIT | **Commercial** |
| Version | 13.0.3 | 5.1.1 | 3.35.1 | 10.1.7 | 4.0.6 |
| Rendering | DOM/SVG nodes | canvas (@antv/g) | canvas | canvas | canvas (SVG opt.) |
| Tree layout | none built-in (dagre/elkjs examples) | **built-in**: compact-box, indented, dendrogram, radial | breadthfirst + dagre/ELK ext. | hierarchical levels only | **most complete**: TreeLayout, layeredDigraph, doubleTree, radial |
| Free drag / click / pan-zoom | all built-in | all built-in behaviors | all built-in | all built-in | all built-in |
| React + TS | **nodes are React components**; bundled types | imperative mount; official React-node plugin | imperative; types "provisional/WIP" | imperative; types bundled | imperative; TS-first |
| Judge-by-looks gallery | reactflow.dev/examples (huge) | g6.antv.antgroup.com/en/examples | **none hosted** (repo demos only) | visjs examples site | gojs.net/latest/samples (dark-theme org-chart editor) |
| Cost | free | free | free | free | $3,995 / $6,990 / $11,950; watermark unlicensed |

**1. React Flow (@xyflow/react) — my recommendation.** Nodes are plain React
components, so the asset card is JSX (trivial to theme dark-violet) and the
clickable name is a real `<button>` — keyboard and screen-reader accessibility
for free. Built-in: free node drag, pan/zoom, click/select, edge labels. No
built-in tree layout — follow the official dagre or elkjs example, or a ~30-line
hand-rolled tidy layout (no extra dep). ~147KB raw bundle; one CSS import;
needs a sized container. v13 gotchas: `paneClickDistance` → `paneDragThreshold`,
`nodeClickDistance` removed, `Handle` → `HandleBounds`.
Links: https://reactflow.dev/examples · https://reactflow.dev/examples/layout/dagre ·
https://reactflow.dev/examples/layout/elkjs · https://reactflow.dev/examples/nodes/custom-node ·
https://reactflow.dev/examples/edges/edge-label-renderer ·
https://reactflow.dev/examples/nodes/stress ·
https://reactflow.dev/learn/tutorials/mind-map-app-with-react-flow

**2. AntV G6 v5 — strongest free canvas option.** Built-in tree layouts
(compact-box, indented, dendrogram, mindmap) and declarative behaviors
(`drag-element`, `drag-canvas`, `zoom-canvas`, collapse-expand) — you configure,
not build. Official `@antv/g6-extension-react` renders real React components as
nodes: the closest free match to "asset cards on a canvas". Heavier and
more-concept-heavy than React Flow; example-driven docs.
Links: https://g6.antv.antgroup.com/en/examples ·
https://g6.antv.antgroup.com/en/examples/scene-case/tree-graph/indented-tree/ ·
https://g6.antv.antgroup.com/en/examples/layout/compact-box/basic/ ·
https://g6.antv.antgroup.com/en/examples/behavior/canvas/drag/ ·
https://g6.antv.antgroup.com/en/examples/element/custom-node/react-node/

**3. Cytoscape.js — solid, but wrong shape here.** Battle-tested MIT canvas
graph lib; breadthfirst built-in, dagre/ELK extensions; all gestures core.
But: **no hosted demo gallery** (js.cytoscape.org/demos/ is 404; demos live in
the repo and run locally) — hard to judge by looks, which is your chosen method;
and canvas-drawn nodes make "asset card with a clickable name" a hit-testing
exercise rather than a component. TS types marked provisional.
Links: https://github.com/cytoscape/cytoscape.js/tree/master/documentation/demos ·
https://cytoscape.org/cytoscape.js-dagre/ · https://cytoscape.org/cytoscape.js-elk/?demo=layered

**4. vis-network — quickest to start, weakest fit.** Hierarchical layout only
(levels; no expand/collapse, no tree toolkit); nodes draggable by default.
Card nodes, quantity edge labels and selection styling all hand-rolled; it's a
network viewer, not a tree toolkit.
Links: https://visjs.github.io/vis-network/examples/ ·
https://visjs.github.io/vis-network/examples/network/layout/hierarchicalLayout.html ·
https://visjs.github.io/vis-network/examples/network/layout/hierarchicalLayoutMethods.html

**5. GoJS — best looks-per-effort, paid.** Most complete tree family; the org
chart editor sample is dark-themed by default and color-coded — visually the
closest to "a nicer file tree". Individual $3,995 / Team $6,990 / Group $11,950;
unlicensed use watermarks. Only if budget appears.
Links: https://gojs.net/latest/samples/ ·
https://gojs.net/latest/samples/orgChartEditor.html · https://gojs.net/latest/pricing

**Rejected, with verified reasons:** ECharts — free per-node dragging is not
built-in (official Handbook hand-rolls it; apache/echarts#17635). Sigma.js —
real `enableNodeDrag`, but no tree layout and WebGL is overkill at ~50 nodes.
three.js — you'd rebuild picking, drag, layout, labels and a11y from scratch;
strictly more work than 2D for a visual effect nobody asked for. react-arborist /
react-complex-tree / rc-tree — DOM reorder-only, no free dragging on a surface
(fine fallback if the surface requirement ever drops). reagraph — unverifiable
(npm 403, dead domain). Hand-rolled SVG forest — viable (~150–300 lines, zero
deps) but you'd own drag/zoom/layout/focus/a11y; not recommended over React Flow
unless the dependency itself is the objection.

**My ease-of-use ranking for this feature:** React Flow > G6 > Cytoscape >
vis-network > GoJS (if budget allowed). React Flow is the "easy yet not too
complex" pick for a React app: everything is a component, interactions are
built-in, and the gallery lets you judge looks in two minutes. G6 wins if you
want literal canvas with built-in tree layouts and collapse/expand out of the box.

## Design (library-agnostic core)

**Assembly — one pure function, the only real logic**
(`frontend/src/utils/genealogy.ts`):
`buildGenealogyForest(assets, boms, items)` → forest nodes.
- Maps: asset→BOM (`bom.asset_id`), BOM→items (`item.xbom_id`), items→child
  assets (`item.component_asset_id`; NULL skipped).
- Roots = assets that are no BOM item's component (in-degree 0) — includes every
  stand-alone purchased asset; cycle members surface as roots after cuts.
- DFS with a **path-local visited set** (mirrors `rolled_up_costs`'s cycle cut)
  + depth cap (suggest 20; real data is ~4).
- Diamonds (one asset under two parents) expand under each parent — standard
  BOM explosion; every asset appears at least once.
- Node: `{ id, kind: 'asset', code, name, status, procurementType,
  rolledUpCost?, unpricedCount?, quantity /* on the parent edge */, children }`.
  `kind: 'artifact'` is reserved (drawing/doc render path; no data yet) — that
  is the "room" the design keeps.
- Unclaimed BOMs (`asset_id` NULL) never appear — they have no subject asset.

**Widget (Edit-Asset)** — same component, `rootId` = current asset, depth-limited
(root + children expanded, deeper levels behind the node's collapse toggle),
fixed height (~`h-72`), `fitView`. Node name click →
`moduleNavigator.navigateTo('/asset/' + id)` ("clicking each node directly takes
me to the Asset"). Header link "Open full genealogy →" → `/asset-genealogy/{id}`.

**Full page** (`frontend/src/pages/AssetGenealogy.tsx`, route
`/asset-genealogy/{id}` via one App.tsx case) — entire forest; entry asset
highlighted (violet ring) and auto-centered (`fitView` bounds on that node);
click node → highlight/select; click name → navigate; Back button →
`/asset/{id}` (AddAssetWizard precedent). No sidebar entry.

**Surface mechanics** — explicit container height (MainLayout's `overflow-auto`
otherwise fights dragging); auto-layout on mount (React Flow: dagre TB example
pattern or hand-rolled tidy; G6: compact-box); free drag afterwards; positions
held in component state only.

**Look** — match the app: panel `#1c1c1f`, borders `#3f3f46`, violet-400 accent,
text `#fafafa`/`#a1a1aa`; node card = code + name (status dot optional); edge
label `×quantity`; selected node brighter/violet ring.

## Files touched

- **New**: `frontend/src/utils/genealogy.ts` (pure assembler) + its test;
  `frontend/src/components/AssetGenealogyTree.tsx` (library wrapper + node card,
  props: forest-or-rootId, depth cap, interactive flag);
  `frontend/src/pages/AssetGenealogy.tsx` (full page).
- **Modified**: `frontend/src/pages/Assets.tsx` (widget below the Rolled-up Cost
  aside, ~line 910); `frontend/src/App.tsx` (import + `case 'asset-genealogy'`);
  `frontend/package.json` (chosen library; `vitest` as the one new devDependency
  — no frontend test runner exists today, and the assembler is the only non-trivial
  logic).
- **Backend**: none.

## Implementation outline

1. Install `@xyflow/react` + `vitest` (the two new deps; rationale in the shortlist).
2. `genealogy.ts` assembler + tests first (logic, no UI).
3. `AssetGenealogyTree` component + node card, themed.
4. Full page + App.tsx route case.
5. Widget mount in Assets.tsx.
6. Manual verification pass (below), reindex per CLAUDE.md after edits.

## Verification

- **Assembler tests** (vitest): linear chain; diamond (asset in two BOMs appears
  under both); cycle A↔B cut without hanging; stand-alone asset as single-node
  root; NULL `component_asset_id` skipped; unclaimed BOM ignored; depth cap.
- **Manual** (devcontainer — `sh -c` form per project rules):
  `docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm run dev"`.
  Edit-Asset for Rocket Upper Stage (ASSET-048) → widget shows its subtree; name
  click → asset page. `/asset-genealogy/48` → forest highlights + centers the
  entry; drag nodes; pan/zoom. Create a cycle through the BOM edit UI → tree
  still renders, no hang.
- No git commits unless you ask; reindex after edits per CLAUDE.md.

## Settled for approval (override any of these when approving)

- **Library: React Flow** — top of the ease-of-use ranking: nodes are React
  components (the asset card is JSX; the clickable name is a real `<button>`,
  so keyboard/screen-reader a11y comes free), drag/pan/zoom/click built in,
  MIT, huge example gallery. Runner-up: G6, if you want literal canvas with
  built-in tree layouts — the assembler/page/widget design is library-agnostic,
  so a swap only touches the tree component and its layout.
- **Widget depth**: root + children expanded, deeper levels behind each node's
  collapse toggle (a fixed two-level slice is a one-prop change if preferred).
- **vitest**: the one new devDependency — its cycle/diamond tests guard the
  feature's biggest correctness risk (naive recursion hanging the browser on
  cyclic BOM data).
