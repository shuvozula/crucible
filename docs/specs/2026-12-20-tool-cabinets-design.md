# Work-Instruction round 3b — tool cabinets, New-Tool, WI bubble routing

## Context

Round 3a landed the tools registry: `GET /api/tools`, the Tools DataPage
(`/tools`, `/tools/{id}` drawer), and the work-instruction detail pane's
Required-tools bubbles linking to `/tools/{id}`. This round gives tools a
physical home and a creation path:

1. **New-Tool button + form** on the Tools page.
2. **A dedicated tool cabinet in every work center** — a small node on the
   floor map. Clicking it opens a side panel listing the tools present as
   bubble icons linking to the Tool page.
3. **Work-instruction tool bubbles retarget**: a placed tool links to its
   work-center page with the cabinet panel open on that tool, showing the
   tool and its location.

## Decisions

- **Location is a column on `tools`, not a join table.**
  `work_center_id INTEGER REFERENCES work_centers(id) ON DELETE SET NULL` +
  index. A tool sits in exactly one cabinet; unassigned covers the rest.
  Rejected: many-to-many tool↔center — one cabinet per center, so the
  relation is one-to-many and a column is the honest shape.
- **Seed placement is derived from first mention** (edit `d037` in place —
  unshipped, demo DB is destroyed on redeploy). For each comma phrase, the
  center of the first step (ordered `work_instruction_id, step_number,
  sub_number, id`) listing that phrase, matched by **exact trimmed-string
  equality**. Substring matching would cross-wire near-twin seed names
  ("Calibrated torque driver" vs "Calibrated torque wrench" vs "torque
  multiplier"). A phrase never mentioned stays Unassigned (none today).
- **The cabinet node always renders**, even at zero tools — the count badge
  shows 0 (WC-COMP has no seeded tools; that is the point of the case).
  Position comes from the existing free-spot endpoint
  (`GET /api/work-centers/{id}/free-spot?width=120&height=80`), which already
  avoids stations inside the floor polygon (PostGIS-proven, tested for all 5
  seeded centers; 422 when nothing fits). Fallback `{x: 20, y: 20}` only on
  that 422/failure — degenerate floors.
- **The cabinet panel is the house `SideDrawer`** + `PanelField`, not a
  hand-rolled chrome copy. `?tool={id}` is a deep link: it persists while the
  panel is open and is cleared via `replaceState` on close. An invalid or
  cross-center `?tool` falls back to list mode. Station and cabinet panels are
  mutually exclusive — both are fixed right-hand panels and would stack.
- **WI bubble retarget is one pure function**: `toolDestination(tool)` →
  `/work-centers/{wc}?tool={id}` when placed, `/tools/{id}` when not. The
  bubble's tooltip names the cabinet when the center resolves.
- **Placement is create-time only.** The New-Tool form picks a location;
  there is no tool editor or mover. `shortcut: no relocation UI, add when the
  shop starts moving tools between cabinets.`
- **The API pre-checks duplicate names** (422): `tools.name` is UNIQUE, so
  without the check a duplicate insert surfaces as a driver 500.

## Changes

### Backend

- `migration/m20261220_036_create_tools.rs` — `work_center_id` column +
  `tools_center_idx`; `down()` drops index + column (edit in place).
- `models/tools.rs` — `work_center_id: Option<i32>` (Serialize carries it to
  the client, enabling `toolDestination`).
- `migration/d20261220_037_seed_tools.rs` — placement-derivation INSERT;
  keeps the `NOT EXISTS` idempotency guard.
- `services/tools_service.rs` — `create_tool`.
- `api/tools.rs` — `POST /tools` + `POST /api/tools`: blank name 422,
  duplicate name 422, unknown `work_center_id` 422, 201 `{status, data}`.

### Frontend

- `services/api.ts` — `tools.create` (done).
- `utils/workInstructionRouting.ts` — `toolDestination`.
- `pages/Tools.tsx` — New-Tool dialog (Name, Description, Location select
  from `workCenters.getAll()`), `refreshKey` refetch after create (the list
  loads once), Location `PanelField` on the drawer, `ToolRow` gains
  `work_center_id`.
- `components/WorkCenterMap.tsx` — `CabinetNode` (Archive icon, count badge
  that does **not** hide at 0), `nodeTypes` entry, `buildNodes` cabinet
  params, `onCabinetClick` prop, non-draggable.
- `pages/WorkCenters.tsx` — tools + free-spot fetch joined into the detail
  load; `readToolParam`/`writeToolParam`; cabinet-open + selected-tool state;
  `ToolCabinetDrawer` (list mode: bubbles → `/tools/{id}`; selected mode:
  tool card + Location row + link); exclusivity with station selection in
  both directions; reset on center switch; close clears `?tool`.
- `pages/WorkInstruction.tsx` — `ToolRow` gains `work_center_id`; centers
  fetch (degrading) for the cabinet tooltip; bubble `onClick` →
  `toolDestination`.

## Tests

- `backend/tests/api/tools_api_test.rs` — POST valid → 201 and the row
  appears in GET; duplicate name → 422; unknown center → 422; blank name →
  422; every seeded tool has a non-null `work_center_id`; spot mappings
  "Leak check rig" → WC-TEST, "CNC mill" → WC-MACH (center ids resolved via
  `work_centers_service::get_all_work_centers` + code, never hardcoded).
- `frontend/src/utils/workInstructionRouting.test.ts` — `toolDestination`
  placed/unassigned branches and the null guard.

## Verification

1. `docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo check && cargo test"`
   — migrations run in every test DB, proving the edited m036 + d037 end-to-end.
2. `docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm run build && npx vitest run"`
   (never `npm run lint` — never configured).
3. Reindex Qdrant (CLAUDE.md).
4. User destroys + redeploys the cluster, then spot-checks `/tools`
   (New-Tool dialog), `/work-centers/{id}` (cabinet node, panel, `?tool=`
   deep link, exclusivity with station drawer) and `/work-instructions/9103`
   (step bubbles retarget).

## Risks

- The m036/d037 in-place edits will **not** apply to a DB that already ran
  the old versions — the destroy-and-redeploy flow is the mitigation.
- Derived placement = first-mention center; a tool needed at several centers
  lives in the first one that mentions it.
- `free-spot` knows nothing about the cabinet node or station draft cards —
  minor visual-overlap risk on cramped floors.
- No tool editor: name/description/location are set at creation only.