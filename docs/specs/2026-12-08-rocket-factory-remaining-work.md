# Remaining-work tracker — rocket/factory seed + BOM cost

Companion to [2026-12-08-rocket-factory-seed-and-bom-cost.md](2026-12-08-rocket-factory-seed-and-bom-cost.md).
Tracks **only the remainder**; the spec holds the full design. Plan of record:
`~/.claude/plans/please-take-a-look-virtual-rocket.md` (approved 2026-12-08).

Legend: `[ ]` todo · `[~]` in progress · `[x]` done

**Status 2026-12-08: all code and automated verification complete. Only the manual UI pass remains (user).**

## 1. Backend

- [x] **Bug fix**: `rolled_up_costs` unpriced accumulation, `backend/src/services/xboms_service.rs` —
  `unpriced += 1` → `unpriced += child.unpriced_count`. Live-verified: Rocket Upper Stage
  returns `unpriced_count: 3` (old code yielded 2)
- [x] Steps 1–5 audited against spec: m014 migration, i32 model/API, endpoint enrichment,
  seed migration (all 29+10 assets / 10 BOMs / 38 items row-exact), mod.rs registration — complete
- Skipped (approved plan, Push-back 1): BOM timestamp stagger inside d015 — cosmetic, migration
  may already be applied on a DB

## 2. Frontend (spec Step 6)

- [x] `frontend/src/utils/money.ts` — `formatMoney(value: unknown): string` created (beside `relativeTime.ts`)
- [x] `frontend/src/pages/BOMManagement.tsx` — `XbomRow` fields added, lucide `DollarSign` imported,
  green chip after item-count span
- [x] `frontend/src/pages/XBomItem.tsx` — `bom` prop fields added, lucide import, cost card in the
  **Edit-BOM** header (not the item-form one), quantity `step="1" min="1"`, submit sends the
  number (stale `as_str()` comment deleted)
- [x] `frontend/src/pages/Assets.tsx` — lucide import extended, BomPanel state type gained both
  fields, green chip next to `{b.item_count ?? 0} items`; SearchSelect meta skipped (per plan)
- `frontend/src/types/index.ts` — no change (verified)

## 3. Tests (spec Step 7)

- [x] `backend/tests/services/xbom_items_service_test.rs` — self-contained rewrite (own asset/BOM
  fixtures, i32 quantities, `rust_decimal` import dropped; all 4 test fns + assertions +
  find_related coverage kept). Compile block gone.
- [x] `backend/tests/services/work_orders_service_test.rs` — own asset fixture, `find_related`
  assertion kept, comments fixed; `Decimal` import stays (work_orders.quantity is still Decimal)
- [x] `backend/tests/services/xboms_service_test.rs` — own unclaimed BOM before pool assertion;
  `test_rolled_up_costs` (total 35, **unpriced 3** — regression guard for the accumulation bug)
  and `test_rolled_up_costs_cycle_terminates` (A↔B → both (0,0), terminates) added

## 4. Verification

- [x] `cargo check && cargo test` — **106 passed / 0 failed** (26.52s), 2026-12-08
- [x] `cargo run --bin migrate -- up` — clean on fresh Postgres 16. Note: the k3d cluster is
  empty (no dev DB exists), so this ran against a throwaway `postgres:16` container
  (`DATABASE_URL` override via host.docker.internal:5433), torn down afterwards
- [x] `npm run build` (tsc + vite) — green; pre-existing chunk-size warning only
- [x] psql spot-checks — `quantity` = integer; 39 assets (ASSET-019..057), 0 old-seed rows;
  10 BOMs; 38 items; buy 29 / make 10; 15 unpriced (5 purchased + 10 make assemblies)
- [x] `curl /api/xboms` — all 10 totals + unpriced counts match the spec Step-5 table
  (RUS = **3** ✓). Wire types settled: `rolled_up_cost` serializes as string,
  `unpriced_count` as number — `formatMoney`'s `Number()` coercion covers both
- [ ] Manual UI pass (user): list chips, Edit-BOM card, deep-link reload, BomPanel chip, integer quantity
- [x] `/reindex` after each edit phase; post-reindex sweep clean — only d015 itself (the deletion
  mechanism) references old seed codes/names; rewritten tests are seed-independent
