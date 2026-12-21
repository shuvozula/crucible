# Work-Instruction round 2 — station pins & center/station queues

Follow-up to `docs/specs/2026-12-20-work-instruction-step-routing-design.md` (Phase 1, uncommitted
on `feature/work-instruction-step-routing`). Four items came out of screenshot review of the live
pages:

1. The asset name next to the instruction title should be clickable → the asset page.
2. The work-center mentions in the step detail pane (Work center field, Deliver-to line) should be
   clickable → that work center.
3. Sub-steps should be able to pin an exact **workstation** where the center's machinery is the
   constraint; centers with several benches stay center-assigned.
4. Every work center / workstation should show a **queue** of waiting work orders (count on the
   list, badges on the floor map), and the detail side-panel should show those WOs as a vertical,
   bottom-less bucket of WO bubbles.

## Approaches considered (the queue mechanism)

- **Derived queues (chosen).** A WO is queued at a center when the instruction attached to it
  routes steps into that center and the WO is not `completed`/`cancelled`; at a station when a step
  pinned to that station belongs to the WO. `GET /api/work-instruction-steps` already returns every
  row with `work_order_id`, so the existing six seeded WOs populate the Machining / Test / Weld /
  Assembly queues — no new table, no new seed rows.
- **Stored queue table (rejected).** Dead data: nothing in the app moves a WO through a queue until
  step completion lands (phase 3 of the phase-1 spec). A table nobody writes is a table nobody reads.
- **`work_orders.work_center_id` as the queue key (rejected).** One owning center per WO cannot show
  a route that spans centers — and it is NULL in every seed row anyway.

Consequence, stated plainly: the queue lists **every unfinished WO whose route touches the
center/station** — route order, not progress position. Narrowing to "next up" needs step
completion, which is deliberately out of scope.

## Other decisions

- **Station pinning is seed-only.** There is no step editor anywhere; instructions are a seeded
  catalog (the phase-1 spec scoped authoring out). Add the column, seed two pins, display them. No
  editor, no picker.
- **Extend the uncommitted `m035`, no new migration.** The column belongs to the same unshipped
  feature and the demo DB is destroyed on every deploy.
  ⚠ The edited `m035` will **not** apply to a database that already ran the old one — the
  destroy-and-redeploy flow is the mitigation.

## Schema — extend `m20261220_035_step_routing.rs`

- `work_instruction_steps.work_station_id INTEGER REFERENCES work_stations(id) ON DELETE SET NULL`
  + index `work_instruction_steps_station_idx`; `down()` drops both.
- `None` = the whole center can run the step; a set id pins it to one bench.

## Seed — edit `d20261219_034_seed_work_instructions.rs` in place

House rule: seed-data fixes edit the existing `d*` migration, never a follow-up. New `STATION_PINS`
const `(instruction_id, step_number, sub_number, station_code)` + one idempotent UPDATE per pin
(`WHERE work_station_id IS NULL` guard), resolved by join on `work_stations.code` — codes, never
ids:

- 9103 step **1.1** → `WS-MACH-01` (CNC Mill Bay) — the dry-fit runs on the CNC mill.
- 9103 step **1.2** → `WS-MACH-03` (Manual Mill Station) — the torque sequence runs at the bench.
- Everything else stays center-assigned, matching the "pin only where the bench is exact" rule.

## Backend

- `models/work_instruction_steps.rs` — `work_station_id: Option<i32>` beside `work_center_id`.
- `services/work_instructions_service.rs` — `get_routing_steps` gains a stations map-join (id →
  code/name) exactly like the centers map, and three more keys per row: `work_station_id`,
  `work_station_code`, `work_station_name`. No API or route change; both existing prefixes serve it.

## Frontend

- `utils/workInstructionRouting.ts` — `RoutingStep` gains the three station fields; two pure fns:
  `workOrdersQueuedAtCenter(steps, orders, centerId)` and `workOrdersQueuedAtStation(steps, orders,
  stationId)`. Both: rows whose key matches → distinct `work_order_id` → drop orders with status
  `completed`/`cancelled` → sort by the WO's earliest `(step_number, sub_number, id)` at that key so
  the bucket reads in route order.
- `pages/WorkInstruction.tsx` — header asset becomes a violet link (`/asset/{id}`, XBomItem
  DetailRow precedent); the Work center field and the Deliver-to center become links to
  `/work-centers/{id}`; a new **Workstation** field shows when `work_station_id` is set. The step
  load swaps `getSteps` for the routing endpoint (it carries the station name), filtered to the
  instruction — same `(step_number, sub_number, id)` order, so the first-step preselect is unaffected.
- `pages/WorkCenters.tsx` — list table gains a **Queue** column; a local `QueueBucket` component
  (open-bottom container, `LabelBubble` pills: label = work_order_number, tooltip = instruction
  title) is used twice: inside `StationDrawer` for the station queue, and above **Routed work** for
  the center queue with the count in the heading. The list branch fetches routing steps + WO rows
  alongside centers; the detail branch adds WO rows for the status filter.
- `components/WorkCenterMap.tsx` — `stationQueueCounts` prop flows through `buildNodes` into
  `StationNodeData.queueCount`; a station node renders a small violet count badge when > 0.

## UI sketch — the bucket

```
QUEUED WORK ORDERS · 3
╭────────────────────╮
│ ( WO-003 )         │
│ ( WO-005 )         │
│ ( WO-006 )         │   ← open at the bottom, bubbles stack top-down
╰───────────────────╯     in route order
```

## Tests

- `backend/tests/api/work_instructions_api_test.rs` — extend `test_work_instruction_step_routing`:
  exactly the two pinned 9103 steps come back with `work_station_id` set and an enriched
  `work_station_name`; center-assigned steps keep `null`.
- `frontend/src/utils/workInstructionRouting.test.ts` — queue fns: distinct WOs only;
  completed/cancelled excluded; the station fn ignores center-only steps; route-order sort.

## Deferred (not justified yet)

- An in-app step editor / pin picker (precondition: instruction authoring).
- Step completion, progress-position queues, and any stored queue table (phase 3).