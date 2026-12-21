# Work-Instruction Step Routing — Design

**Date:** 2026-12-20 · **Branch:** `main`
**Status:** Approved by the user 2026-12-20 (scope: "do all of it — child-steps, deliver-tos,
standard steps; routes/edges can wait").
**Builds on:** [2026-12-17-work-centers-design.md](2026-12-17-work-centers-design.md) (centers →
stations) and [2026-12-19-work-order-todo-and-instructions-design.md](2026-12-19-work-order-todo-and-instructions-design.md)
(instructions + steps, WO attach/approve).

---

## Intent

External feedback (First Resonance ION's model) says work-instruction steps should be taggable
per Work Center, so one instruction routes across several centers, with child steps, standard
steps, and operator queue handoffs. Checked against the code, **one** of those is a real gap:

`work_instruction_steps` has no work-center link at all — its columns are `step_number,
description, required_tools, safety_precautions, quality_checkpoints, estimated_time,
sequence_number`. Multi-center routing is currently *impossible*, not merely unmodeled.

Already true, no change needed:

- **Center/station hierarchy.** `work_centers` (WC-MACH / WELD / COMP / ASSY / TEST) →
  `work_stations` (`m20261217_028`). Centers are zones, stations are benches. The feedback's
  "model identical benches as one Work Center" *is* the existing house model.
- **Separate WOs for sub-assemblies.** Multiple WOs per asset already work; BOM consumption is
  `xbom_items`.

### Goals

- A step belongs to a Work Center; one instruction can span several.
- Steps nest (parent + children, labelled `1`, `1.1`, `1.2`).
- Handoff is visible: a step's detail shows where the work goes next, derived — never stored.
- Both new surfaces read the same data: grouping on the instruction page, and a "routed work"
  view per center. Work Orders show which centers their instruction touches.

### Non-goals

- **`routes` / `route_steps` / `route_edges`.** `m20261217_028`'s header defers routes to
  Work-Orders; Work-Orders landed (PR #21) and the graph was never built. A step-level center tag
  is the **linear** answer to that; the graph is the **branch/merge** answer. They are mutually
  exclusive designs — this doc takes the linear one (§Deferred).
- **No step editor.** Instructions remain a seeded catalog (carried over from the 2026-12-19 spec).
- **No operator surface.** No role, shift, assignment or shop-floor device exists, so step
  completion is not built here (§Deferred).
- **No per-station tagging.** Stations stay a layout concern.

---

## Approaches considered

- **Where to tag the step** — (a) **Work Center FK** (chosen); (b) Work Station FK. (b) pins a
  step to one bench, which breaks shared queues and contradicts the feedback's own advice not to
  hardcode benches into instructions. (c) A `routes`/`route_edges` graph — larger build, only
  earns its keep when a route must fork and merge.
- **Child-step numbering** — (a) **keep `step_number` INTEGER + add `sub_number`** (chosen);
  (b) a TEXT sort key (`"1.0"`, `"1.1"`). Text ordering puts `"10"` before `"2"`, so (b) is a bug
  waiting for step 10. Children share the parent's `step_number`; `sub_number` 0 is the step
  itself, 1+ are children. Order by `(step_number, sub_number, id)`.
- **Deliver-to** — (a) **derived from ordering + center tags** (chosen); (b) a stored
  `deliver_to_step_id`. (b) goes stale the moment a step is reordered. Derived is free.
- **Completion state** — deferred (§Deferred). When built: `completed_at`/`completed_by`, **no
  status enum**. `completed_at IS NOT NULL` is done; `in_progress`/`blocked` are skipped until
  something needs them. This also avoids a new PG ENUM type and the `ALTER TYPE … ADD VALUE`
  -inside-a-transaction trap that made `m20261219_033` sit awkwardly in the Migrator vector.
- **Surfacing** — the user picked **both**: grouping on the instruction page *and* a per-center
  panel. One shared endpoint serves both, so neither surface does N+1 fetches.

---

## Phase 1 — Step routing, child steps, derived centers

### Schema

New `backend/src/migration/m20261220_035_step_routing.rs`, registered in the **schema block** of
the Migrator vector in `migration/mod.rs` (after `m20261219_031`, before the data block) so the
columns exist before `d20261219_034` seeds steps.

```sql
ALTER TABLE work_instruction_steps ADD COLUMN IF NOT EXISTS
  work_center_id INTEGER REFERENCES work_centers(id) ON DELETE SET NULL;
ALTER TABLE work_instruction_steps ADD COLUMN IF NOT EXISTS
  parent_step_id INTEGER REFERENCES work_instruction_steps(id) ON DELETE CASCADE;
ALTER TABLE work_instruction_steps ADD COLUMN IF NOT EXISTS
  sub_number INTEGER NOT NULL DEFAULT 0;
CREATE INDEX IF NOT EXISTS work_instruction_steps_center_idx ON work_instruction_steps (work_center_id);
CREATE INDEX IF NOT EXISTS work_instruction_steps_parent_idx ON work_instruction_steps (parent_step_id);
```

`down()` drops the two indexes, then the three columns.

No self-relation in SeaORM: the API returns a flat list and the frontend nests it client-side.
`Relation` gains only a `WorkCenter` belongs_to.

### Backend

- `models/work_instruction_steps.rs` — add `work_center_id: Option<i32>`,
  `parent_step_id: Option<i32>`, `sub_number: i32`; add the `WorkCenter` belongs_to variant
  (template: `models/work_instructions.rs`).
- `services/work_instructions_service.rs` — `get_work_instruction_steps` changes its single
  `order_by(StepNumber)` to `(step_number, sub_number, id)`.
- **New** `get_routing_steps(db, Option<i32> work_center_id, Option<i32> work_order_id)` in the
  same service: steps enriched by row-enrichment map join with `work_centers.code/name`,
  `work_instructions.title`, `work_orders.work_order_number` — the pattern from
  `work-centers-design.md` §4, as used by `work_centers_service::shape_map`.
- **New** `GET /api/work-instruction-steps` with the two optional filters, folded into
  `api/work_instructions.rs` (which already owns `/work-instructions/{id}/steps`) and registered in
  `api/mod.rs`. Route table copies the existing convention — every route registered twice, bare and
  `/api`-prefixed. Handler returns `Ok(HttpResponse)` with the `{status, data}` envelope, never
  `Err`.

### Frontend

- **New** `utils/workInstructionRouting.ts` — pure functions, mirroring `utils/workOrderLanes.ts`:
  - `groupStepsByCenter(steps, centers)` → `[{centerId, centerName, steps}]`, order preserved,
    unassigned last.
  - `nestChildSteps(steps)` → parent/child tree.
  - `deliverTo(steps)` → the center of the next **top-level** step (`parent_step_id IS NULL`) whose
    center differs; `null` when consecutive steps share a center or the center is unset.
  - `centersForWorkOrder(steps)` → distinct center ids.
  Plus `workInstructionRouting.test.ts` (vitest, mirrors `workOrderLanes.test.ts`).
- `services/api.ts` — `workInstructionSteps.getAll({workCenterId?, workOrderId?})` beside the
  `workInstructions` block, same `jsonResponse<T>` unwrap.
- `pages/WorkInstruction.tsx` — extend `StepRow` with `work_center_id`, `parent_step_id`,
  `sub_number`; fetch `api.workCenters.getAll()` alongside the existing load for id→name; replace
  the flat step list with grouped + nested rows (nesting precedent:
  `components/AssetGenealogyTree.tsx`; badges via `components/LabelBubble.tsx`); add a **Deliver
  to** row in the step detail pane.
  ⚠ The load effect preselects `stepRows[0].id`. Grouping must not reorder or hide that row or the
  initial selection lands on nothing.
- `pages/WorkCenters.tsx` — a read-only **"Routed work"** panel for the selected center:
  instruction title, WO number, step, deliver-to.
- `pages/WorkOrders.tsx` — center chips on the WO card, from the routing endpoint grouped by
  `work_order_id`. `work_orders.work_center_id` stays the *owning* center; the chips are derived
  and additive.
  ⚠ The card is draggable and its code notes "the icon is a sibling, not a child: nested buttons
  are invalid HTML" — chips must be spans or siblings.

### Seed — edit `d20261219_034_seed_work_instructions.rs` in place

House rule: seed-data fixes edit the existing `d*` migration, never a follow-up.

- Extend the `STEPS` const tuple with a work-center **code**, resolved to `work_center_id` by a
  VALUES-join on `work_centers.code` — the same discipline as the existing `asset_code` join.
  Never hardcode ids.
- Tag the 18 existing steps so instructions actually span centers (9103 Turbo-pump Engine Build:
  WC-MACH → WC-MACH → WC-TEST; 9105 NDT: WC-TEST throughout; 9106 Machining: WC-MACH).
- Add child steps to **one** instruction (9103) to exercise nesting end-to-end.
- `down()` unchanged — it enumerates the same ids.
- ⚠ The `WHERE NOT EXISTS` guard means **existing DBs keep untagged steps**; the demo DB must be
  recreated.

### Tests

- **As built:** `backend/tests/api/work_instructions_api_test.rs` gained
  `test_work_instruction_step_routing` rather than a new service-test file. The routing view is a
  *route* (two prefixes, a query parser, an envelope), so it belongs with the other route tests,
  and that file already had the `test_db` fixture wired. One fat test asserts: both prefixes serve
  it; seeded steps carry `work_center_id` and are enriched with the center/instruction/work-order
  names; the seed nests children and routes one instruction across centers; rows arrive in
  `(step_number, sub_number)` order; both filters narrow correctly; a non-integer filter is a
  readable 422.
- `frontend/src/utils/workInstructionRouting.test.ts` — grouping order, unassigned-last, nesting,
  and the three `deliverTo` cases (different center → that center; same center → null; unset →
  null).

---

## Deferred

### Standard steps *(not justified yet)*

**Precondition: an in-app step editor or instruction-authoring surface.** Today there is none — the
2026-12-19 spec explicitly scoped it out and instructions are a seeded catalog. A standard-step
library whose only writer is a migration is a table nothing populates; the payoff ("every station
follows the same revision-controlled instructions") only exists once people author steps in-app.

When built: `standard_steps` (id, code UNIQUE, name, description, required_tools,
safety_precautions, quality_checkpoints, estimated_time, nullable `work_center_id`, timestamps) +
model/service/api copied from `xbom_items`; `work_instruction_steps.standard_step_id` FK ON DELETE
SET NULL; a `POST /api/work-instructions/{id}/steps` (does not exist today) so a standard step can
be dropped into an instruction; an "Add standard step" dialog and a "Standard" LabelBubble; ~4
seeded standards. Deliberately skipped: editing standards in-app, and per-step overrides.

### Step execution & the deliver-to write path *(not justified yet)*

**Precondition: an operator surface** — role, assignment, or a shop-floor device. `completed_at`
with nobody to fill it is dead data. The *information* half of handoff ships in Phase 1 (derived
deliver-to); the write path is what is premature.

When built: `completed_at TIMESTAMP NULL`, `completed_by INTEGER NULL`; done =
`completed_at IS NOT NULL`; `PUT /api/work-instruction-steps/{id}/complete` plus a reset; the
center's Routed-work panel gains complete/uncomplete toggles.

### `routes` / `route_edges`

The 2026-12-17 graph (routes, route_steps, route_edges with lead times and travel cost/time).
Step-level center tags cover linear routing; the graph only earns its keep when a route must fork
and merge, or for route optimization (Dijkstra/A*). Revisit on a real branch/merge need.

---

## Verification

All cargo/npm **in the devcontainer** — `docker exec crucible-dev-container sh -c "cd
/workspace/backend && …"`.

1. `cargo build --tests` + `cargo test --test mod` — migrations run inside every test DB, which
   proves `m035` plus the edited `d034` end-to-end. **Done 2026-12-20:** the routing test and the
   19 neighbouring work-instruction / work-order / work-center tests pass.
2. `npx tsc --noEmit` and `npx vitest run`. **Done 2026-12-20:** typecheck clean, 13/13 routing
   util tests pass. **Never `npm run lint`** — never configured.
3. Recreate the demo DB (throwaway postgres:16) so the re-tagged `d034` steps land. **Not done** —
   the user's own DB keeps its untagged steps until recreated.
4. Live browser checks (`/work-instructions/9103`, `/work-centers` → WC-TEST, `/work-orders`).
   **Not done** — the data layer behind all three is covered by (1) and (2); only the rendering is
   unverified.
5. Reindex Qdrant after edits.

## Risks

- **Existing demo DBs keep untagged steps** — `WHERE NOT EXISTS` won't re-update. A recreated DB is
  required.
- **Initial step selection** on `WorkInstruction.tsx` breaks if grouping reorders the list.
- **Invalid HTML** if center chips become buttons inside the draggable WO card.
- `work_orders.work_center_id` becomes ambiguous once steps route — it stays the *owning* center
  and the chips are additive, rather than redefining the column.