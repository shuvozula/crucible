# Work-instruction authoring — detailed create form + nested steps

Status: **approved** (design decisions 2026-12-26; implemented 2026-12-28).
Plan of record: `/Users/shuvo/.claude/plans/we-need-to-create-dazzling-penguin.md`.

## Context

Work-instruction authoring is read-mostly: the catalog page (`frontend/src/pages/WorkInstruction.tsx`)
has a minimal New dialog (title, version, description, OPTIONAL raw asset-id number input) and
**steps exist only as seed data** (`d20261219_034`: 9 instructions / 18 steps). This change adds a
detailed create form: asset compulsory, ordered steps with full detail, inline nested sub-steps
(Step → sub-step → sub-sub-step), and CAD staying exclusive to Assets (a do-not-build constraint —
no cad columns exist on WI/WO/steps anywhere; the detail page keeps its read-only asset-CAD block).

## User decisions (2026-12-26)

1. **Deliver-To: stored, required on every step.** `deliver_to_location TEXT NULL` in DDL; required
   enforced at API (422) + form, not `SET NOT NULL` (a terminal step has no next center; the value
   may be a bin/bench/center/shipping — free text covers all). The derived `deliverTo()` is deleted;
   surfaces show the authored text.
2. **Tools: new `step_tools` join table** with FKs to `tools(id)` (registry instances). Picker =
   multi-select over `api.tools.getAll` (chosen step's work-center instances sorted first).
   `required_tools` TEXT stays legacy (d037's input; new steps never write it). WI-detail bubbles
   read join rows — `resolveStepTools` rewritten to direct id lookup. Seeded steps backfilled by a
   new `d044` migration (exact trimmed-phrase matching, d037's rule).
3. **Form: detailed create page** at `/work-instructions/new`, replacing the minimal New dialog
   (one create path). Detail page stays read-only.
4. **WI→WO tech debt:** the DDL FK already exists (`m20261219_033`). Fix is model-side only —
   `Relation::WorkOrder` + `impl Related` — **no migration**.

## Verified findings (2026-12-28, pre-implementation recon)

- Steps table already has almost everything (`m001` + `m20261220_035`): `step_number`, `description`
  (NOT NULL), `required_tools`, `safety_precautions`, `quality_checkpoints`, `estimated_time`,
  `sequence_number`, `work_center_id`, `work_station_id`, `parent_step_id` (self-FK CASCADE),
  `sub_number` (0 = step; children share parent's `step_number`, 1+ among siblings).
- `POST /api/work-instructions` requires only `title`; `asset_id` optional, bare nullable INTEGER,
  no FK. `d034` seeds every WI **with** `asset_id` (`JOIN assets a ON a.asset_code = v.asset_code`),
  so `SET NOT NULL` is safe on fresh databases.
- The WI detail page and WorkCenters routed-work panel both consume the **routing endpoint**
  (`GET /work-instruction-steps`, filtered client-side), not `GET /work-instructions/{id}/steps`.
  The old endpoint has **no frontend consumers** — enrichment lands on the routing endpoint only.
- `deliverTo()` has exactly two callers: WorkInstruction.tsx (detail pane) and WorkCenters.tsx
  (`routedRows` → routed-work panel handoff span). Both switch to the stored column.
- Work-center validation precedent: `api/tools.rs` checks station existence + `is_cabinet` +
  `work_center_id` match via `work_stations_service::get_work_station_by_id` — the POST-step
  handler mirrors it (but a step's station must be a **station**, not a cabinet).
- House FK-add pattern (`m20250602_006`): `DO $$ … IF NOT EXISTS (pg_constraint.conname) … END $$`
  + `down()` via `DROP CONSTRAINT IF EXISTS`.
- `api.workInstructions.getSteps` has no callers; `react-router-dom` is unused (App switches on the
  first path segment; `/boms/new` is parsed page-side by BOMManagement).

## How

### Schema

- **`m20261226_043_step_authoring.rs`** (schema block, registered before the data seeds):
  `CREATE TABLE IF NOT EXISTS step_tools (id SERIAL PK, step_id INTEGER NOT NULL REFERENCES
  work_instruction_steps(id) ON DELETE CASCADE, tool_id INTEGER NOT NULL REFERENCES tools(id) ON
  DELETE RESTRICT, UNIQUE(step_id, tool_id))`; `ALTER TABLE work_instruction_steps ADD COLUMN IF
  NOT EXISTS deliver_to_location TEXT`; `ALTER TABLE work_instructions ALTER COLUMN asset_id SET NOT
  NULL` + FK `fk_work_instructions_asset_id` → `assets(id)` ON DELETE RESTRICT (DO-block guarded).
  Reversible `down()`.
- **`d20261226_044_backfill_step_tools.rs`** (data block, registered **after d037** — the tool
  instances must exist): backfill `step_tools` by splitting `required_tools`
  (`string_to_array`/`unnest`/`btrim`, exact match vs `tools` via the tooling asset's name and
  `t.work_center_id = s.work_center_id` — d037's rule; `ON CONFLICT DO NOTHING` for idempotency).
  Deliver-to backfill: top-level steps get the **next top-level step's center name** (first routed
  next; inner join skips an unrouted next step — seeded steps are all routed), terminal → `'Complete'`;
  child steps inherit their parent's value. Guarded by `deliver_to_location IS NULL` (idempotent).

### Backend

- **`models/work_instructions.rs`**: `Relation::WorkOrder` belongs_to + `impl Related<work_orders::Entity>`
  (debt pay-down; no caller switches to `find_related` in this change).
- **`models/work_instruction_steps.rs`**: add `deliver_to_location: Option<String>`.
- **`models/step_tools.rs`** (new): `StepTool` entity for the join table (id, step_id, tool_id),
  wired with `Relation` on both FKs (`belongs_to` steps + tools, `impl Related`) plus the matching
  `has_many` on `work_instruction_steps`/`tools` — the app layer stays 100% ORM, no raw SQL (d044's
  backfill SQL is migration-only, house pattern).
- **`services/work_instructions_service.rs`**: `create_step(db, instruction_id, parent_step_id,
  description, work_center_id, work_station_id, estimated_time, safety, checkpoints,
  deliver_to_location, tool_ids)` — computes `step_number` (max+1 top-level) / `sub_number`
  (0 top-level; parent's `step_number` + next among siblings), inserts the step, then `step_tools`
  rows. `get_routing_steps` enriched with `tool_ids` (grouped join read) + `deliver_to_location`.
- **`api/work_instructions.rs`**:
  - `POST /work-instructions/{id}/steps` (registered bare + `/api`, mirroring the GET steps route):
    body `{description, work_center_id, work_station_id?, estimated_time?, tool_ids?,
    safety_precautions?, quality_checkpoints?, deliver_to_location, parent_step_id?}`.
    422s: missing/blank description, missing work center, unknown center, station unknown /
    not-in-center / **is a cabinet**, unknown tool id, parent unknown / foreign instruction /
    parent chain already 3 deep, missing/blank deliver-to. 201 envelope with the created step.
  - `create_work_instruction`: 422 `"asset_id is required"` when absent (unknown-asset 422 stays);
    docblock updated.
- **Tests**: `work_instructions_api_test.rs` — flip the asset-less create POST to expect 422;
  add step-authoring coverage (valid POST both prefixes, nested sub-step numbering, third-tier
  rejection, missing deliver-to 422, `tool_ids` persisted). `work_orders_api_test.rs` — the
  gate-test WI fixture gains `asset_id` (a seeded asset is in scope).

### Frontend

- **`pages/WorkInstructionForm.tsx`** (new): back link; asset `SearchSelect` (required,
  `api.assets.getAll(q)`); title/version/description; "Add step" opens the house step dialog
  (name, work center required, workstation optional filtered to the center's non-cabinet stations,
  est. time, tool checkbox list sorted center-first, safety, checkpoints, deliver-to required);
  step rows show depth-aware labels + edit/remove **while unsaved**; "+ sub-step" is a `<span>`
  trigger (nested-button hazard) opening an **inline indented editor** (same fields, compact),
  hidden at depth 2. Save chains POSTs (WI → steps, parents before children, parent ids mapped
  from responses) then navigates to `/work-instructions/{id}`.
- **`pages/WorkInstruction.tsx`**: dispatch `seg[1] === 'new'` → form (page-side, `/boms/new`
  precedent — **no App.tsx change**); New button → `moduleNavigator.navigateTo('/work-instructions/new')`;
  detail pane Deliver-to reads the stored column (plain text); tool bubbles read `tool_ids`.
- **`utils/workInstructionRouting.ts`**: `RoutingStep` gains `deliver_to_location?`, `tool_ids?`;
  `nestChildSteps` stamps a depth-aware `label` on each `StepNode` from the tree path (1 → 1.1 →
  1.1.1); `stepLabel` kept for the flat WorkCenters routed panel (its two-tier formula collides at
  three tiers, so nested views use `StepNode.label`); `deliverTo` deleted; `resolveStepTools`
  rewritten to `resolveStepTools(toolIds, tools)` direct-id lookup.
- **`pages/WorkCenters.tsx`**: `routedRows` drops the `deliverTo` handoff; the routed-work panel
  shows `step.deliver_to_location` when present.
- **`services/api.ts`**: `workInstructionSteps.create(instructionId, data)`.

## Verification

- Devcontainer: `docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo build && cargo test"`;
  `cd /workspace/frontend && npm run build && npx vitest run` (never `npm run lint`).
- Recreate a demo DB (throwaway-postgres recipe) so m043/d044 land; live check: create a WI with
  asset + three-tier steps, detail page renders labels/stored deliver-to/tool bubbles; WO board,
  center queues, routed-work unchanged; 422s fire without asset / deliver-to.
- Reindex Qdrant after edits (CLAUDE.md).

## Risks

- `SET NOT NULL` on `asset_id` fails on any live DB holding asset-less WIs — demo-DB recreation is
  the mitigation (house flow).
- Save chain is non-transactional: a failed step POST leaves a partial instruction (WO-attach
  precedent; drafts are not editable yet, retry = re-create).
- d044 backfill matching is exact-trimmed — a phrase d037 never saw would silently drop (none
  today: d037 find-or-creates every phrase).