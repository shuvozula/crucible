# Work-Order form fixes — approved-only dropdown, no Approve button, draft persistence, seed alignment

Date: 2026-12-21 · Spec of record for the four Work-Orders module fixes requested 2026-12-21.

## Why

Four pain points on the Work-Orders module:

1. The WO form's work-instruction picker was a datalist input + **Add** button — the pick
   should add the row immediately, with no Add button.
2. The **Approve** button on attached instruction rows didn't belong there.
3. Navigating from the form to a Work-Instruction page and **Back lost the form state** —
   `WorkOrderForm` remounts fresh on `popstate` (all state is local `useState`).
4. **Seed data:** every active Work-Order must show only *approved* work instructions;
   WO-002 and WO-004 each had one attached instruction and both were `draft` (9102, 9104).

User decisions (2026-12-21):

- The dropdown shows **Approved only**.
- **"lets remove the status 'active' altogether"** — the `active` WI status goes away from
  the whole system.
- Seed: **flip 9102/9104 to approved and seed 2 new Draft Work-Instructions with steps,
  unattached** — so every work order shows only approved rows of work-instructions associated.

## How it got built

### 1. `active` status removed everywhere

- `backend/src/models/work_instructions.rs` — `Active` variant, `Display` arm and `FromStr`
  arm deleted; doc comment records that the PG enum keeps the legacy `active` value (PG
  cannot drop enum values — same treatment as m031's legacy WO statuses) while the Rust enum
  no longer models it. A wire `active` is now a readable 422.
- `backend/src/api/work_orders.rs` — the ToDo → In Progress gate clears on `Approved` only.
- m001's enum type: unchanged. No test referenced `WorkInstructionStatus::Active`.

### 2. WO form picker: select-to-add, approved-only

`frontend/src/pages/WorkOrderForm.tsx` — the datalist input + Add button is one controlled
`<select value="">`: picking a row calls `addInstruction(id)` immediately; the controlled
value stays `""` so every pick fires and the select self-resets. The catalog filter is
`status === 'approved'` and unattached. The `pick` state and its parse-error branch are gone.

### 3. Approve button removed from attached rows

`approveInstruction` and the button's `<td>` (plus the empty header `<th>`) deleted — the
table drops to ID/Title/Version/Status. `api.workInstructions.update` stays in the client:
it mirrors a live, backend-tested route (`backend/tests/api/work_orders_api_test.rs` approves
via PUT); it merely lost its last frontend caller. Stale comments in `WorkOrders.tsx` (drawer)
and the form's header/banner reworded.

### 4. Form state survives navigation (sessionStorage draft)

House precedent: `WorkOrders.tsx` remembers the asset drawer via lazy `useState` + a persist
effect. Same shape, but **sessionStorage** (per-tab; a form draft must not resurrect in a
later session):

- Key: `wo-form-draft:edit:{woId}` / `wo-form-draft:new:{assetId}`.
- A persist effect (gated `!loading && !saving`) writes
  `{quantity, priority, notes, attached, createdId}` on every change.
- The load effect still fetches everything (`assetLabel`/`woNumber` come from the server);
  a cached draft wins for the persisted fields, and the catalog exclusion set is built from
  the cached attached ids. Restoring `createdId` makes the "a failed attach must not
  re-create it on retry" comment true across remounts (it wasn't).
- Cleared on submit success, **Cancel** and **Back to Work Orders** (one `exit()` helper).
  Navigating to a WI row is a peek — the draft survives, browser Back restores the form.

### 5. Seed: every WO shows approved rows + two unattached drafts

`backend/src/migration/d20261219_034_seed_work_instructions.rs`, edited in place (house rule;
`down()` enumerates from the consts):

- 9102 `draft`→`approved`, 9104 `draft`→`approved`, 9106 `active`→`approved` — WO-001…006
  each carry exactly one approved attached instruction.
- New **9107** (ASSET-059, "First-Stage Engine Spin Test", 3 steps, WC-TEST) and **9108**
  (ASSET-060, "Frame Weld Repair Procedure", 3 steps, WC-WELD → WC-TEST), both `draft`,
  unattached — they demo the approved-only dropdown. No station pins added (the routing test
  asserts `pinned.len() == 2`); d037 derives the new steps' tools on a fresh DB.
- ⚠ The edited d034 does **not** re-run on an existing DB (migrations are tracked) and an
  old DB's 9106 row (`'active'`) fails the new enum's deserialization — the demo DB must be
  **recreated** (house destroy-and-redeploy flow).

### 6. Docs

- `docs/db_schemas/mes_schema.md` — the work_instructions status comment now reads
  `'draft', 'approved', 'obsolete' ('active' legacy, unused)`.

## Verification

- `docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo build && cargo test"`
- `docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm run build && npx vitest run"`
  (`npm run lint` is never configured — not run.)
- Grep sweep: no `WorkInstructionStatus::Active`, no `active` key in `WI_STATUS_COLORS`, no
  `'active'::work_instruction_status_type` left in seeds.
- Fresh-DB manual pass: dropdown lists approved unattached rows only; pick adds immediately;
  no Add/Approve buttons; edit → WI page → Back restores the form; catalog shows 9107/9108
  as drafts; ToDo → In Progress passes with approved rows and 422s with none attached.